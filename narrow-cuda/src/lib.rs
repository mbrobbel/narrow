//! Read fixed-width Narrow arrays in cuda-oxide kernels.
//!
//! [`Cuda::upload`] creates an independent device allocation. During a
//! [`launch`], [`Arguments::read`] borrows the array for the kernel. On the
//! device, [`Rows::new`] gives the kernel access to individual rows.

mod launch;

pub use launch::{Arguments, Output, launch};

use cuda_core::{CudaStream, DeviceBuffer, DeviceCopy, DriverError, IntoResult, sys};
use narrow::{
    array::{Array, ArrayStorage},
    buffer::{Buffer, BufferRef, SliceBuffer},
    collection::Collection,
    fixed_size::FixedSize,
    layout::fixed_size_primitive::FixedSizePrimitive,
    length::Length,
};
use std::{borrow::Borrow, error::Error, fmt, marker::PhantomData};

/// Storage for a Narrow array that owns its device memory.
pub enum Cuda {}

/// A contiguous, immutable device allocation.
pub struct Values<T>(DeviceBuffer<T>);

impl<T> Length for Values<T> {
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl<T: FixedSize + DeviceCopy> ArrayStorage<T> for Cuda {
    type Memory = Values<T>;
}

/// An error copying a primitive array to the GPU.
#[derive(Debug)]
#[non_exhaustive]
pub enum UploadError {
    /// A custom buffer lent fewer values than its collection length.
    TooShort { required: usize, actual: usize },
    /// Allocation or transfer failed.
    Driver(DriverError),
}

impl fmt::Display for UploadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort { required, actual } => {
                write!(f, "upload requires {required} elements, found {actual}")
            }
            Self::Driver(err) => err.fmt(f),
        }
    }
}

impl Error for UploadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::TooShort { .. } => None,
            Self::Driver(err) => Some(err),
        }
    }
}

impl Cuda {
    /// Copies the first `source.len()` values from the array's backing slice.
    ///
    /// Like Arrow export, this borrows the contiguous buffer once. For
    /// custom storage the borrowed slice determines the values, even if
    /// its implementation of [`Collection::view`] disagrees.
    ///
    /// The stream selects the context. The blocking transfer uses its
    /// default stream and can wait for other work in that context.
    /// The caller can drop the host array as soon as the copy returns.
    pub fn upload<T: FixedSize + DeviceCopy, S: Buffer>(
        stream: &CudaStream,
        source: &Array<T, S>,
    ) -> Result<Array<T, Self>, UploadError> {
        let values = source.as_buffer().buffer_ref().borrow();
        let data = prefix(values, source.len())?;
        let buffer = copy_to_device(stream, data).map_err(UploadError::Driver)?;
        Ok(Array::from_buffer(Values(buffer)))
    }
}

fn copy_to_device<T: DeviceCopy>(
    stream: &CudaStream,
    data: &[T],
) -> Result<DeviceBuffer<T>, DriverError> {
    use cuda_core::{RawDeviceBuffer, completion, memory};

    let bytes = std::mem::size_of_val(data);
    if bytes == 0 {
        return DeviceBuffer::from_host(stream, data);
    }
    check_stream(stream)?;
    let ctx = stream.context();
    let default = ctx.default_stream();
    let mut ptr = 0;
    // SAFETY: The context is current and the allocation is uniquely owned.
    unsafe { sys::cuMemAlloc_v2(&mut ptr, bytes).result()? };
    // SAFETY: Transfer ownership of the fresh cuMemAlloc allocation before copying.
    let storage = unsafe { RawDeviceBuffer::from_raw_parts(ptr, bytes, ctx.clone()) };
    // SAFETY: Both spans cover exactly `bytes`. A synchronous copy releases
    // the host borrow, but CUDA can still be moving staged data to the GPU.
    let copied = unsafe { memory::memcpy_htod_sync(ptr, data.as_ptr(), bytes) };
    if let Err(error) = default.synchronize() {
        let _ = completion::retain_until_complete(storage, &default);
        return Err(error);
    }
    copied?;
    // SAFETY: This allocation contains only the copied, initialized T values.
    unsafe { DeviceBuffer::from_storage_copy(storage, data.len()) }
}

// Synchronizing during CUDA graph capture invalidates the graph.
fn check_stream(stream: &CudaStream) -> Result<(), DriverError> {
    stream.context().bind_to_thread()?;
    let mut status = sys::CUstreamCaptureStatus_enum_CU_STREAM_CAPTURE_STATUS_NONE;
    // SAFETY: The stream is live and its context is current.
    unsafe { sys::cuStreamIsCapturing(stream.cu_stream(), &mut status).result()? };
    if status != sys::CUstreamCaptureStatus_enum_CU_STREAM_CAPTURE_STATUS_NONE {
        return Err(DriverError(
            sys::cudaError_enum_CUDA_ERROR_STREAM_CAPTURE_UNSUPPORTED,
        ));
    }
    Ok(())
}

fn prefix<T>(values: &[T], len: usize) -> Result<&[T], UploadError> {
    values.get(..len).ok_or(UploadError::TooShort {
        required: len,
        actual: values.len(),
    })
}

/// Storage for kernel arguments borrowed during a [`launch`].
pub struct CudaView<'a>(PhantomData<&'a Cuda>);

/// A borrowed device address and element count. Only the GPU reads the data.
#[derive(Clone, Copy)]
pub struct DeviceSlice<'a, T> {
    ptr: *const T,
    len: usize,
    borrow: PhantomData<&'a [T]>,
}

impl<'a, T> DeviceSlice<'a, T> {
    fn new(buffer: &'a DeviceBuffer<T>) -> Self {
        let (ptr, _) = cuda_host::read_only_device_buffer_arg(buffer);
        Self {
            ptr: ptr as *const T,
            len: buffer.len(),
            borrow: PhantomData,
        }
    }
}

impl<T> Length for DeviceSlice<'_, T> {
    fn len(&self) -> usize {
        self.len
    }
}

impl<'a, T: FixedSize + DeviceCopy> ArrayStorage<T> for CudaView<'a> {
    type Memory = DeviceSlice<'a, T>;
}

/// Rows accessible on the current GPU.
pub struct Rows<'a, T: FixedSize>(Array<T, SliceBuffer<'a>>);

impl<'a, T: FixedSize + DeviceCopy> Rows<'a, T> {
    /// Borrows the array inside a kernel.
    ///
    /// # Safety
    /// Call on the GPU with an argument from [`Arguments::read`]. The
    /// allocation must remain readable and immutable on this device for
    /// the lifetime of the borrow. Declare the kernel as `unsafe fn` so
    /// its launcher requires the caller to uphold these conditions.
    pub unsafe fn new(array: &'a Array<T, CudaView<'_>>) -> Self {
        let data = array.as_buffer();
        // SAFETY: cuda-oxide supplies an aligned, non-null pointer even for
        // an empty buffer. The caller guarantees device access for this borrow.
        let slice = unsafe { std::slice::from_raw_parts(data.ptr, data.len) };
        Self(Array::from_buffer(FixedSizePrimitive::from_buffer(slice)))
    }

    /// Returns the value at `index`, or `None` if it is out of bounds.
    ///
    /// The pinned cuda-oxide backend cannot yet compile the `Option<T>`
    /// return type on the GPU when `T` is `i128` or `u128`.
    pub fn view(&self, index: usize) -> Option<T> {
        self.0.view(index)
    }
}

impl<T: FixedSize> Length for Rows<'_, T> {
    fn len(&self) -> usize {
        self.0.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upload_uses_the_logical_prefix() {
        let values = [10, 20, 30];
        assert_eq!(prefix(&values, 2).unwrap(), [10, 20]);
        assert!(prefix(&values, 0).unwrap().is_empty());
        assert!(matches!(
            prefix(&values, 4),
            Err(UploadError::TooShort {
                required: 4,
                actual: 3
            })
        ));
    }
}
