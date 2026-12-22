//! Store a Narrow array in existing CUDA device buffers.
//!
//! Wrap the buffers on the host and pass them to a cuda-oxide launcher.
//! Inside the kernel, borrow the incoming slices as an [`Array`](narrow::array::Array)
//! with [`SliceBuffer`](narrow::buffer::SliceBuffer) storage.
//!
//! ```
//! use cuda_core::DeviceBuffer;
//! use narrow::{array::Array, length::Length};
//! use narrow_cuda::{CudaDeviceBuffer, Values};
//!
//! fn wrap(buffer: DeviceBuffer<i32>) -> Array<i32, CudaDeviceBuffer> {
//!     let len = buffer.len();
//!     let array = Array::from_buffer(Values::from_device_buffer(buffer));
//!     assert_eq!(array.len(), len);
//!     array
//! }
//! ```

use std::fmt;

use cuda_core::{DeviceBuffer, DeviceCopy};
use narrow::{
    array::ArrayStorage, bitmap::BitmapError, fixed_size::FixedSize, layout::ArrayItem,
    length::Length, nullability::Nullability,
};

/// Device storage for numeric arrays with optional validity.
///
/// The host can inspect the length and borrow the buffer for a launch.
/// Reading a row requires storage accessible to the calling processor.
///
/// ```compile_fail,E0599
/// use narrow::{array::Array, collection::Collection};
/// use narrow_cuda::CudaDeviceBuffer;
///
/// fn read_on_host(array: &Array<i32, CudaDeviceBuffer>) -> Option<i32> {
///     array.view(0)
/// }
/// ```
pub enum CudaDeviceBuffer {}

/// One device element per row. Wrapping a buffer moves the handle without copying data.
///
/// `Values<Option<T>>` stores a `DeviceBuffer<T>` and an optional validity bitmap.
/// An omitted bitmap means every row is valid. Borrow the buffers for a
/// launch or recover both with [`into_parts`](Self::into_parts). Replacing a
/// single buffer could invalidate the checked bitmap range or CUDA context.
///
/// ```compile_fail,E0599
/// use narrow_cuda::Values;
///
/// fn replace(values: &mut Values<Option<i32>>) {
///     values.as_device_buffer_mut();
/// }
/// ```
pub struct Values<T: ArrayItem<Base: FixedSize + DeviceCopy>> {
    values: DeviceBuffer<T::Base>,
    validity: <T::Nulls as Nullability>::Validity<(DeviceBuffer<u8>, usize)>,
}

impl<T: ArrayItem<Base: FixedSize + DeviceCopy>> Values<T> {
    /// Borrows the values buffer for an input parameter.
    ///
    /// In generic code, `T: FixedSize + DeviceCopy` supports both `T` and
    /// `Option<T>` columns. Both store the same scalar type on the device.
    /// This borrow gives no information about which rows are valid. For
    /// `Values<Option<T>>`, use [`validity`](Self::validity) to check for a bitmap.
    ///
    /// Adding `Option<T>: ArrayItem` can prevent Rust from inferring that
    /// the base type is `T`. Omit that redundant bound or make the mapping
    /// explicit with `Option<T>: ArrayItem<Base = T, Nulls = Nullable>`.
    ///
    /// ```
    /// use cuda_core::{DeviceBuffer, DeviceCopy};
    /// use narrow::{array::Array, fixed_size::FixedSize, layout::ArrayItem};
    /// use narrow_cuda::CudaDeviceBuffer;
    ///
    /// fn buffer<I: ArrayItem<Base: FixedSize + DeviceCopy>>(
    ///     column: &Array<I, CudaDeviceBuffer>,
    /// ) -> &DeviceBuffer<I::Base> {
    ///     column.as_buffer().as_device_buffer()
    /// }
    ///
    /// fn inputs<T: FixedSize + DeviceCopy + ArrayItem>(
    ///     required: &Array<T, CudaDeviceBuffer>,
    ///     nullable: &Array<Option<T>, CudaDeviceBuffer>,
    /// ) {
    ///     let _: &DeviceBuffer<T> = buffer(required);
    ///     let _: &DeviceBuffer<T> = buffer(nullable);
    /// }
    /// ```
    #[must_use]
    pub fn as_device_buffer(&self) -> &DeviceBuffer<T::Base> {
        &self.values
    }
}

impl<T: FixedSize + DeviceCopy> Values<T> {
    /// Wraps an existing allocation without transferring any data.
    #[must_use]
    pub fn from_device_buffer(buffer: DeviceBuffer<T>) -> Self {
        Self {
            values: buffer,
            validity: (),
        }
    }

    /// Borrows the buffer exclusively for an output parameter.
    pub fn as_device_buffer_mut(&mut self) -> &mut DeviceBuffer<T> {
        &mut self.values
    }

    /// Returns the original buffer without copying its contents.
    #[must_use]
    pub fn into_device_buffer(self) -> DeviceBuffer<T> {
        self.values
    }
}

/// Why [`Values::try_from_parts`] rejected the buffers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValuesErrorKind {
    /// The buffers belong to different CUDA contexts.
    ContextMismatch,
    /// The bitmap does not cover every row at the supplied bit offset.
    InvalidBitmap(BitmapError),
}

/// A failed [`Values::try_from_parts`] conversion that retains the original inputs.
pub struct ValuesError<T> {
    kind: ValuesErrorKind,
    parts: Box<(DeviceBuffer<T>, DeviceBuffer<u8>, usize)>,
}

impl<T> ValuesError<T> {
    /// Returns the reason construction failed.
    #[must_use]
    pub fn kind(&self) -> ValuesErrorKind {
        self.kind
    }

    /// Recovers both buffers and the original bit offset without copying data.
    #[must_use]
    pub fn into_parts(self) -> (DeviceBuffer<T>, DeviceBuffer<u8>, usize) {
        *self.parts
    }
}

impl<T> fmt::Debug for ValuesError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.kind, f)
    }
}

impl<T> fmt::Display for ValuesError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            ValuesErrorKind::ContextMismatch => {
                f.write_str("values and validity buffers belong to different CUDA contexts")
            }
            ValuesErrorKind::InvalidBitmap(error) => error.fmt(f),
        }
    }
}

impl<T> std::error::Error for ValuesError<T> {}

impl<T: FixedSize + DeviceCopy> Values<Option<T>> {
    /// Wraps an all-valid column without allocating a bitmap.
    #[must_use]
    pub fn from_values(values: DeviceBuffer<T>) -> Self {
        Self {
            values,
            validity: None,
        }
    }

    /// Wraps values and a packed Arrow validity bitmap without copying data.
    /// The bit at `offset` describes the first row.
    ///
    /// # Errors
    ///
    /// Returns [`ValuesError`] if the buffers belong to different CUDA contexts
    /// or if the bitmap cannot cover all rows starting at `offset`.
    /// Recover the inputs with [`ValuesError::into_parts`] to correct the error and retry.
    ///
    /// ```
    /// use cuda_core::DeviceBuffer;
    /// use narrow::array::Array;
    /// use narrow_cuda::{CudaDeviceBuffer, Values, ValuesError};
    ///
    /// fn wrap(values: DeviceBuffer<i32>, bits: DeviceBuffer<u8>, offset: usize)
    ///     -> Result<Array<Option<i32>, CudaDeviceBuffer>, ValuesError<i32>>
    /// {
    ///     let column = Values::try_from_parts(values, bits, offset)?;
    ///     let array = Array::<_, CudaDeviceBuffer>::from_buffer(column);
    ///     Ok(array)
    /// }
    /// ```
    pub fn try_from_parts(
        values: DeviceBuffer<T>,
        bits: DeviceBuffer<u8>,
        offset: usize,
    ) -> Result<Self, ValuesError<T>> {
        let rows = values.len();
        let bytes = bits.len();
        let kind = if values.context() != bits.context() {
            ValuesErrorKind::ContextMismatch
        } else if offset
            .checked_add(rows)
            .is_none_or(|end| end > bytes.saturating_mul(8))
        {
            ValuesErrorKind::InvalidBitmap(BitmapError::OutOfBounds {
                offset,
                bits: rows,
                bytes,
            })
        } else {
            return Ok(Self {
                values,
                validity: Some((bits, offset)),
            });
        };
        Err(ValuesError {
            kind,
            parts: Box::new((values, bits, offset)),
        })
    }

    /// Borrows the validity bitmap and its bit offset when present.
    #[must_use]
    pub fn validity(&self) -> Option<(&DeviceBuffer<u8>, usize)> {
        self.validity.as_ref().map(|(bits, offset)| (bits, *offset))
    }

    /// Returns the values and the optional bitmap with its bit offset.
    #[must_use]
    pub fn into_parts(self) -> (DeviceBuffer<T>, Option<(DeviceBuffer<u8>, usize)>) {
        (self.values, self.validity)
    }
}

impl<T: ArrayItem<Base: FixedSize + DeviceCopy>> Length for Values<T> {
    fn len(&self) -> usize {
        self.values.len()
    }
}

impl<T: ArrayItem<Base: FixedSize + DeviceCopy>> ArrayStorage<T> for CudaDeviceBuffer {
    type Memory = Values<T>;
}
