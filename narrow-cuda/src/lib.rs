//! Store a Narrow array in an existing CUDA device buffer.
//!
//! Wrap the buffer on the host. Pass it to a cuda-oxide launcher like any
//! other device buffer. Inside the kernel, use the incoming slice to borrow
//! an [`Array`](narrow::array::Array) with [`SliceBuffer`](narrow::buffer::SliceBuffer)
//! storage.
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

use cuda_core::{DeviceBuffer, DeviceCopy};
use narrow::{array::ArrayStorage, fixed_size::FixedSize, length::Length};

/// Device storage for non-nullable numeric arrays.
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
pub struct Values<T>(DeviceBuffer<T>);

impl<T> Values<T> {
    /// Wraps an existing allocation without transferring any data.
    #[must_use]
    pub fn from_device_buffer(buffer: DeviceBuffer<T>) -> Self {
        Self(buffer)
    }

    /// Borrows the buffer for an input parameter.
    #[must_use]
    pub fn as_device_buffer(&self) -> &DeviceBuffer<T> {
        &self.0
    }

    /// Borrows the buffer exclusively for an output parameter.
    pub fn as_device_buffer_mut(&mut self) -> &mut DeviceBuffer<T> {
        &mut self.0
    }

    /// Returns the original buffer without copying its contents.
    #[must_use]
    pub fn into_device_buffer(self) -> DeviceBuffer<T> {
        self.0
    }
}

impl<T> Length for Values<T> {
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl<T: FixedSize + DeviceCopy> ArrayStorage<T> for CudaDeviceBuffer {
    type Memory = Values<T>;
}
