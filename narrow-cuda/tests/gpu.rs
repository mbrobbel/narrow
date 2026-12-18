//! Exercise the public API from kernels compiled by cuda-oxide.

#![cfg(narrow_cuda_tests)]

use cuda_core::{
    CudaContext, DeviceBuffer, DriverError, LaunchConfig1D, LaunchContractError, PinnedHostBuffer,
    sys,
};
use cuda_host::cuda_module;
use narrow::{array::Array, buffer::SliceBuffer, layout::fixed_size_primitive::FixedSizePrimitive};
use narrow_cuda::{Cuda, CudaView, Rows, launch};
use std::{
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    sync::{Mutex, MutexGuard, mpsc},
    time::Duration,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

// A pending host callback can block CUDA setup in another test on this device.
fn lock_gpu() -> MutexGuard<'static, ()> {
    static GPU: Mutex<()> = Mutex::new(());
    GPU.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

type Input<'a> = Array<f32, CudaView<'a>>;

#[cuda_module]
mod kernels {
    use super::*;
    use cuda_device::{DisjointSlice, kernel, launch_bounds, launch_contract, thread};

    /// # Safety
    /// Keep both input arrays readable on this device until completion.
    #[kernel]
    #[launch_bounds(256)]
    #[launch_contract(domain = 1, block = (256, 1, 1))]
    pub unsafe fn add<'a>(a: Input<'a>, b: Input<'a>, mut out: DisjointSlice<f32>) {
        let lane = thread::index_1d();
        let i = lane.get();
        let Some(dst) = out.get_mut(lane) else {
            return;
        };
        // SAFETY: The launch holds both read leases through completion.
        let (a, b) = unsafe { (Rows::new(&a), Rows::new(&b)) };
        if let (Some(x), Some(y)) = (a.view(i), b.view(i)) {
            *dst = x + y;
        }
    }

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

#[test]
fn reads_owned_and_borrowed_arrays_across_launches() -> TestResult {
    let _guard = lock_gpu();
    const N: u32 = 513;
    let context = CudaContext::new(0)?;
    let stream = context.new_stream()?;
    // SAFETY: The embedded bundle is compiled from the kernels module above.
    let module = unsafe { kernels::load(&context)? };
    let prepared = module.prepare_add(LaunchConfig1D::new(N.div_ceil(256), 256, 0))?;

    let x = |i: u32| 2.0 * i as f32 + 1.0;
    let y = |i: u32| 2048.0 + i as f32;
    let (a, b) = {
        let lhs = (0..N).map(x).collect::<Array<f32>>();
        let values: Vec<_> = (0..N).map(y).collect();
        let rhs: Array<f32, SliceBuffer> =
            Array::from_buffer(FixedSizePrimitive::from_buffer(values.as_slice()));
        (Cuda::upload(&stream, &lhs)?, Cuda::upload(&stream, &rhs)?)
    };

    let mut output = DeviceBuffer::<f32>::zeroed(&stream, N as usize)?;
    for (rhs, same) in [(&b, false), (&a, true), (&b, false)] {
        launch(&stream, &prepared, |args| {
            let lhs = args.read(&a)?;
            let rhs = args.read(rhs)?;
            let out = args.output(&mut output)?;
            // SAFETY: Both descriptors and the exclusive output belong to this launch.
            unsafe { module.add(&stream, &prepared, lhs, rhs, out.into_buffer()) }
        })?;
        let expected: Vec<_> = (0..N)
            .map(|i| x(i) + if same { x(i) } else { y(i) })
            .collect();
        assert_eq!(output.to_host_vec(&stream)?, expected);
    }
    Ok(())
}

#[test]
fn rejects_outputs_sharing_an_allocation() -> TestResult {
    let _guard = lock_gpu();
    let context = CudaContext::new(0)?;
    let stream = context.new_stream()?;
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
    Ok(())
}

#[test]
fn protects_pending_output_after_wait_failure() -> TestResult {
    check_pending_output(Failure::Wait)
}

#[test]
fn attempts_wait_even_when_submission_returns_an_error() -> TestResult {
    check_pending_output(Failure::SubmissionAndWait)
}

#[cfg(panic = "unwind")]
#[test]
fn protects_pending_output_after_unwind() -> TestResult {
    check_pending_output(Failure::Unwind)
}

enum Failure {
    Wait,
    SubmissionAndWait,
    Unwind,
}

fn check_pending_output(failure: Failure) -> TestResult {
    let _guard = lock_gpu();
    let context = CudaContext::new(0)?;
    let stream = context.new_stream()?;
    let other = context.new_stream()?;
    // SAFETY: The embedded bundle is compiled from the kernels module above.
    let module = unsafe { kernels::load(&context)? };
    let prepared = module.prepare_read(LaunchConfig1D::new(1, 32, 0))?;
    let mut output = DeviceBuffer::<i64>::zeroed(&stream, 3)?;
    let input = Cuda::upload(&stream, &[3, 5].into_iter().collect::<Array<i64>>())?;
    let injected = DriverError(sys::cudaError_enum_CUDA_ERROR_INVALID_VALUE);
    let (release, gate) = mpsc::channel();
    let result = catch_unwind(AssertUnwindSafe(|| {
        launch(&stream, &prepared, |args| {
            let input = args.read(&input)?;
            let out = args.output(&mut output)?;
            // SAFETY: Both arguments are registered on this stream.
            unsafe { module.read(&stream, &prepared, input, out.into_buffer())? };
            // Delay stream completion after the kernel, even with blocking launches.
            stream.launch_host_function(move || {
                let _ = gate.recv_timeout(Duration::from_secs(30));
            })?;
            if matches!(failure, Failure::Unwind) {
                resume_unwind(Box::new(()));
            }
            // The wait error must take precedence over a distinct submission error.
            context.record_err(Err::<(), _>(injected));
            if matches!(failure, Failure::SubmissionAndWait) {
                return Err(DriverError(sys::cudaError_enum_CUDA_ERROR_NOT_READY).into());
            }
            Ok(())
        })
    }));
    match failure {
        Failure::Unwind => assert!(result.is_err_and(|payload| payload.is::<()>())),
        Failure::Wait | Failure::SubmissionAndWait => {
            assert!(matches!(result, Ok(Err(LaunchContractError::Driver(e))) if e == injected))
        }
    }
    let pending = output.storage().acquire(&other, false, false);
    release.send(())?;
    assert!(matches!(pending, Err(e) if e.0 == sys::cudaError_enum_CUDA_ERROR_NOT_READY));
    stream.synchronize()?;
    let _read = output.storage().acquire(&other, false, false)?;
    assert_eq!(output.to_host_vec(&other)?, [3, 5, -1]);
    Ok(())
}

#[test]
fn reads_pinned_inputs_and_releases_output_on_submission_error() -> TestResult {
    let _guard = lock_gpu();
    let context = CudaContext::new(0)?;
    let stream = context.new_stream()?;
    let other = context.new_stream()?;
    // SAFETY: The embedded bundle is compiled from the kernels module above.
    let module = unsafe { kernels::load(&context)? };
    let prepared = module.prepare_read(LaunchConfig1D::new(1, 32, 0))?;
    let mut output = DeviceBuffer::<i64>::zeroed(&stream, 3)?;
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
    Ok(())
}
