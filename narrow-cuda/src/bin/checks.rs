//! Run with `./run.sh --bin checks` on a CUDA device.

use cuda_core::{
    CudaContext, DeviceBuffer, DriverError, LaunchConfig1D, LaunchContractError, PinnedHostBuffer,
    sys,
};
use cuda_host::cuda_module;
use narrow::{array::Array, buffer::SliceBuffer, layout::fixed_size_primitive::FixedSizePrimitive};
use narrow_cuda::{Cuda, CudaView, Rows, launch};
use std::{
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    sync::mpsc,
    time::Duration,
};

#[cuda_module]
mod kernels {
    use super::*;
    use cuda_device::{DisjointSlice, kernel, launch_bounds, launch_contract, thread};

    /// # Safety
    /// Keep the input readable on the device until completion.
    #[kernel]
    #[launch_bounds(32)]
    #[launch_contract(domain = 1, block = (32, 1, 1))]
    pub unsafe fn read<'a>(input: Array<i64, CudaView<'a>>, mut out: DisjointSlice<i64>) {
        let lane = thread::index_1d();
        let i = lane.get();
        if let Some(dst) = out.get_mut(lane) {
            // SAFETY: The launch holds the read lease through completion.
            let rows = unsafe { Rows::new(&input) };
            *dst = rows.view(i).unwrap_or(-1);
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let context = CudaContext::new(0)?;
    let stream = context.new_stream()?;
    let other = context.new_stream()?;
    // SAFETY: The embedded bundle is compiled from the kernels module above.
    let module = unsafe { kernels::load(&context)? };
    let prepared = module.prepare_read(LaunchConfig1D::new(1, 32, 0))?;
    let mut output = DeviceBuffer::<i64>::zeroed(&stream, 3)?;

    // SAFETY: Both handles describe the same initialized i64 values.
    let mut alias = unsafe { DeviceBuffer::<i64>::from_storage_copy(output.storage().clone(), 3)? };
    let conflict = launch(&stream, &prepared, |args| {
        args.output(&mut alias)?;
        args.output(&mut output)?;
        Ok(())
    });
    assert!(matches!(conflict, Err(LaunchContractError::Driver(e))
        if e.0 == sys::cudaError_enum_CUDA_ERROR_INVALID_VALUE));

    // Both paths must exclude other streams until the completion event.
    let input = Cuda::upload(&stream, &[3, 5].into_iter().collect::<Array<i64>>())?;
    let injected = DriverError(sys::cudaError_enum_CUDA_ERROR_INVALID_VALUE);
    for unwind in [false, true] {
        if unwind && cfg!(panic = "abort") {
            continue;
        }
        let (release, gate) = mpsc::channel();
        let result = catch_unwind(AssertUnwindSafe(|| {
            launch(&stream, &prepared, |args| {
                let input = args.read(&input)?;
                let out = args.output(&mut output)?;
                // Keep the kernel pending until the other stream tries to read.
                stream.launch_host_function(move || {
                    let _ = gate.recv_timeout(Duration::from_secs(5));
                })?;
                // SAFETY: Both arguments are registered on this stream.
                unsafe { module.read(&stream, &prepared, input, out.into_buffer())? };
                if unwind {
                    resume_unwind(Box::new(()));
                }
                // Make the next synchronization fail before the driver wait.
                context.record_err(Err::<(), _>(injected));
                Ok(())
            })
        }));
        if unwind {
            assert!(result.is_err_and(|payload| payload.is::<()>()));
        } else {
            assert!(matches!(result, Ok(Err(LaunchContractError::Driver(e))) if e == injected));
        }
        let pending = output.storage().acquire(&other, false, false);
        release.send(())?;
        assert!(matches!(pending, Err(e) if e.0 == sys::cudaError_enum_CUDA_ERROR_NOT_READY));
        stream.synchronize()?;
        let _read = output.storage().acquire(&other, false, false)?;
        assert_eq!(output.to_host_vec(&other)?, [3, 5, -1]);
    }

    let mut busy = DeviceBuffer::<u8>::zeroed(&other, 1)?;
    let _writer = busy.storage().acquire(&other, true, false)?;
    for (values, expected) in [
        (vec![], [-1; 3]),
        (vec![i64::MIN, i64::MAX], [i64::MIN, i64::MAX, -1]),
    ] {
        let input = {
            let pinned = PinnedHostBuffer::from_slice(&context, &values)?;
            let host = Array::<i64, SliceBuffer>::from_buffer(FixedSizePrimitive::from_buffer(
                pinned.as_slice(),
            ));
            Cuda::upload(&other, &host)?
        };
        let result = launch(&stream, &prepared, |args| {
            let input = args.read(&input)?;
            let out = args.output(&mut output)?;
            // SAFETY: Both arguments are registered on this stream.
            unsafe { module.read(&stream, &prepared, input, out.into_buffer())? };
            // Cause a cross-stream conflict after the kernel is already queued.
            args.output(&mut busy)?;
            Ok(())
        });
        assert!(matches!(result, Err(LaunchContractError::Driver(e))
            if e.0 == sys::cudaError_enum_CUDA_ERROR_NOT_READY));
        let _read = output.storage().acquire(&other, false, false)?;
        assert_eq!(output.to_host_vec(&other)?, expected);
    }
    println!("Integer reads, empty inputs, alias checks and stream recovery passed");
    Ok(())
}
