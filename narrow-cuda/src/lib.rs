//! Store a Narrow array in existing CUDA device buffers.
//!
//! [`DeviceAllocation`] wraps one buffer. [`Values`] groups the buffers of a
//! numeric array in a [`FixedSizePrimitive`] and checks their CUDA context.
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
    array::ArrayStorage,
    bitmap::{Bitmap, BitmapError},
    buffer::BufferStorage,
    fixed_size::FixedSize,
    layout::{ArrayItem, fixed_size_primitive::FixedSizePrimitive},
    length::Length,
    nullability::Nullability,
    validity::Validity,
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

impl BufferStorage for CudaDeviceBuffer {
    type For<T: FixedSize> = DeviceAllocation<T>;
}

/// One CUDA allocation for a Narrow buffer, including packed bitmap bytes.
///
/// The host can inspect its length without borrowing device memory as a slice.
/// When assembling multiple allocations directly, the caller is responsible
/// for choosing a common context. [`Values`] checks this for numeric arrays.
pub struct DeviceAllocation<T>(DeviceBuffer<T>);

impl<T> DeviceAllocation<T> {
    /// Wraps an existing allocation without transferring any data.
    #[must_use]
    pub fn from_device_buffer(buffer: DeviceBuffer<T>) -> Self {
        Self(buffer)
    }

    /// Borrows the allocation for a launch.
    #[must_use]
    pub fn as_device_buffer(&self) -> &DeviceBuffer<T> {
        &self.0
    }

    /// Borrows the allocation exclusively for an output parameter.
    pub fn as_device_buffer_mut(&mut self) -> &mut DeviceBuffer<T> {
        &mut self.0
    }

    /// Returns the original buffer without copying its contents.
    #[must_use]
    pub fn into_device_buffer(self) -> DeviceBuffer<T> {
        self.0
    }
}

impl<T> Length for DeviceAllocation<T> {
    fn len(&self) -> usize {
        self.0.len()
    }
}

/// A [`FixedSizePrimitive`] whose buffers share a CUDA context.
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
    layout: FixedSizePrimitive<T::Base, T::Nulls, CudaDeviceBuffer>,
}

impl<T: ArrayItem<Base: FixedSize + DeviceCopy>> Values<T> {
    /// Borrows the physical Narrow layout for operations on buffer metadata.
    ///
    /// The borrow is shared so callers cannot replace one of the checked
    /// buffers independently of the other.
    ///
    /// ```compile_fail,E0596
    /// use narrow_cuda::Values;
    ///
    /// fn replace(values: &mut Values<Option<i32>>) {
    ///     values.as_layout().as_buffer_mut();
    /// }
    /// ```
    #[must_use]
    pub fn as_layout(&self) -> &FixedSizePrimitive<T::Base, T::Nulls, CudaDeviceBuffer> {
        &self.layout
    }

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
    /// use narrow_cuda::{CudaDeviceBuffer, Values};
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
    ///
    /// fn wrap<T: FixedSize + DeviceCopy>(a: DeviceBuffer<T>, b: DeviceBuffer<T>) {
    ///     let required = Array::<_, CudaDeviceBuffer>::from_buffer(Values::from_device_buffer(a));
    ///     let nullable = Array::<_, CudaDeviceBuffer>::from_buffer(Values::from_values(b));
    ///     inputs(&required, &nullable);
    /// }
    /// ```
    #[must_use]
    pub fn as_device_buffer(&self) -> &DeviceBuffer<T::Base> {
        let (DeviceAllocation(values), _) =
            T::Nulls::as_parts::<_, CudaDeviceBuffer>(self.layout.as_buffer());
        values
    }
}

impl<T: FixedSize + DeviceCopy> Values<T> {
    /// Wraps an existing allocation without transferring any data.
    #[must_use]
    pub fn from_device_buffer(buffer: DeviceBuffer<T>) -> Self {
        Self {
            layout: FixedSizePrimitive::from_buffer(DeviceAllocation(buffer)),
        }
    }

    /// Borrows the buffer exclusively for an output parameter.
    pub fn as_device_buffer_mut(&mut self) -> &mut DeviceBuffer<T> {
        self.layout.as_buffer_mut().as_device_buffer_mut()
    }

    /// Returns the original buffer without copying its contents.
    #[must_use]
    pub fn into_device_buffer(self) -> DeviceBuffer<T> {
        self.layout.into_buffer().into_device_buffer()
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
    #[cold]
    fn new(
        kind: ValuesErrorKind,
        values: DeviceBuffer<T>,
        bits: DeviceBuffer<u8>,
        offset: usize,
    ) -> Self {
        Self {
            kind,
            parts: Box::new((values, bits, offset)),
        }
    }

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
            layout: FixedSizePrimitive::from_buffer(Validity::from_collection(DeviceAllocation(
                values,
            ))),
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
    /// use cuda_core::{DeviceBuffer, DeviceCopy};
    /// use narrow::{array::Array, fixed_size::FixedSize};
    /// use narrow_cuda::{CudaDeviceBuffer, Values, ValuesError};
    ///
    /// fn wrap<T: FixedSize + DeviceCopy>(
    ///     values: DeviceBuffer<T>, bits: DeviceBuffer<u8>, offset: usize,
    /// ) -> Result<Array<Option<T>, CudaDeviceBuffer>, ValuesError<T>> {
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
        if values.context() != bits.context() {
            return Err(ValuesError::new(
                ValuesErrorKind::ContextMismatch,
                values,
                bits,
                offset,
            ));
        }
        match Bitmap::<CudaDeviceBuffer>::try_from_parts_recover(
            DeviceAllocation(bits),
            values.len(),
            offset,
        ) {
            Ok(mask) => Ok(Self {
                layout: FixedSizePrimitive::from_buffer(Validity::from_parts(
                    DeviceAllocation(values),
                    mask,
                )),
            }),
            Err(error) => {
                let kind = ValuesErrorKind::InvalidBitmap(error.kind());
                let (DeviceAllocation(bytes), _, _) = error.into_parts();
                Err(ValuesError::new(kind, values, bytes, offset))
            }
        }
    }

    /// Borrows the validity bitmap and its bit offset when present.
    #[must_use]
    pub fn validity(&self) -> Option<(&DeviceBuffer<u8>, usize)> {
        let (_, bitmap) = self.layout.as_buffer().as_parts();
        bitmap.map(|bits| (bits.as_buffer().as_device_buffer(), bits.bit_offset()))
    }

    /// Returns the values and the optional bitmap with its bit offset.
    #[must_use]
    pub fn into_parts(self) -> (DeviceBuffer<T>, Option<(DeviceBuffer<u8>, usize)>) {
        let (values, bitmap) = self.layout.into_buffer().into_parts();
        let validity = bitmap.map(|bits| {
            let (bytes, _, offset) = bits.into_parts();
            (bytes.into_device_buffer(), offset)
        });
        (values.into_device_buffer(), validity)
    }
}

impl<T: ArrayItem<Base: FixedSize + DeviceCopy>> Length for Values<T> {
    fn len(&self) -> usize {
        self.as_device_buffer().len()
    }
}

impl<T: ArrayItem<Base: FixedSize + DeviceCopy>> ArrayStorage<T> for CudaDeviceBuffer {
    type Memory = Values<T>;
}
