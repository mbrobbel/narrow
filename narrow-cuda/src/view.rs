use crate::Cuda;
use cuda_core::{DeviceBuffer, DeviceCopy};
use narrow::{
    array::{Array, ArrayStorage},
    buffer::SliceBuffer,
    collection::Collection,
    fixed_size::FixedSize,
    layout::fixed_size_primitive::FixedSizePrimitive,
    length::Length,
};
use std::marker::PhantomData;

/// Storage for kernel arguments borrowed during a [`launch`](crate::launch()).
pub struct CudaView<'a>(PhantomData<&'a Cuda>);

/// A borrowed device address and element count. Only the GPU reads the data.
#[derive(Clone, Copy)]
pub struct DeviceSlice<'a, T> {
    ptr: *const T,
    len: usize,
    borrow: PhantomData<&'a [T]>,
}

impl<'a, T> DeviceSlice<'a, T> {
    pub(super) fn new(buffer: &'a DeviceBuffer<T>) -> Self {
        // Even a zero-length Rust slice requires an aligned, non-null pointer.
        let ptr = if buffer.num_bytes() == 0 {
            std::ptr::dangling()
        } else {
            buffer.cu_deviceptr() as *const T
        };
        Self {
            ptr,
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
    /// Call on the GPU with an argument from [`Arguments::read`](crate::Arguments::read). The
    /// allocation must remain readable and immutable on this device for
    /// the lifetime of the borrow. Declare the kernel as `unsafe fn` so
    /// its launcher requires the caller to uphold these conditions.
    pub unsafe fn new(array: &'a Array<T, CudaView<'_>>) -> Self {
        let data = array.as_buffer();
        // SAFETY: Upload checks alignment and DeviceSlice handles empty buffers.
        // The caller guarantees device access for this borrow.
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
