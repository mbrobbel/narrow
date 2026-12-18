//! Pass Narrow arrays to cuda-oxide kernels as typed, read-only inputs.
//!
//! * [`Cuda::upload`] copies a host array to an owned `Array<T, Cuda>`.
//! * [`launch`] lends the kernel an `Array<T, CudaView<'_>>` through
//!   [`Arguments::read`] and keeps its allocation alive until completion.
//! * Inside the kernel, [`Rows::new`] borrows the device memory as a slice.
//!   [`Rows::view`] reads one value or returns `None` past the end.
//!
//! Applications define the kernels and supply ordinary CUDA output buffers.
//! This crate currently supports non-nullable numeric primitives.

mod launch;
mod upload;
mod view;

pub use launch::{Arguments, Output, launch};
pub use upload::{Cuda, UploadError, Values};
pub use view::{CudaView, DeviceSlice, Rows};

use cuda_core::{CudaStream, DriverError, IntoResult, sys};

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
