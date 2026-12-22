//! An application's kernels and launch code, using only the public storage API.

#![cfg(narrow_cuda_tests)]

use cuda_core::{CudaContext, DeviceBuffer, LaunchConfig1D, LaunchContractError};
use cuda_host::{cuda_async::device_operation::DeviceOp, cuda_module};
use narrow::{
    array::Array, bitmap::Bitmap, buffer::SliceBuffer, collection::Collection,
    layout::fixed_size_primitive::FixedSizePrimitive, length::Length, validity::Validity,
};
use narrow_cuda::{CudaDeviceBuffer, Values};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[cuda_module]
mod kernels {
    use super::*;
    use cuda_device::{DisjointSlice, kernel, launch_bounds, launch_contract, thread};

    #[kernel]
    #[launch_bounds(32)]
    #[launch_contract(domain = 1, block = (32, 1, 1))]
    pub fn double(values: &[i32], mut out: DisjointSlice<i32>) {
        let lane = thread::index_1d();
        let rows = Array::<i32, SliceBuffer>::from_buffer(FixedSizePrimitive::from_buffer(values));
        if let (Some(value), Some(dst)) = (rows.view(lane.get()), out.get_mut(lane)) {
            *dst = value.wrapping_mul(2);
        }
    }

    #[kernel]
    #[launch_bounds(32)]
    #[launch_contract(
        domain = 1,
        block = (32, 1, 1),
        requires = (offset + values.len() <= bits.len() * 8)
    )]
    pub fn masked(values: &[i32], bits: &[u8], offset: usize, mut out: DisjointSlice<i32>) {
        let lane = thread::index_1d();
        let i = lane.get();
        let bitmap = Bitmap::<SliceBuffer>::from_parts(bits, values.len(), offset);
        let rows = Array::<Option<i32>, SliceBuffer>::from_buffer(FixedSizePrimitive::from_buffer(
            Validity::from_parts(values, bitmap),
        ));
        if let Some(dst) = out.get_mut(lane) {
            *dst = match rows.view(i) {
                Some(Some(value)) => value,
                Some(None) => -1,
                None => -2,
            };
        }
    }
}

#[test]
fn wraps_and_recovers_the_same_allocation() -> TestResult {
    let context = CudaContext::new(0)?;
    let stream = context.new_stream()?;
    let buffer = DeviceBuffer::from_host(&stream, &[3_i64, 5])?;
    let id = buffer.storage().allocation_id();
    let mut array = Array::<i64, CudaDeviceBuffer>::from_buffer(Values::from_device_buffer(buffer));
    assert_eq!(array.len(), 2);
    array
        .as_buffer_mut()
        .as_device_buffer_mut()
        .copy_from_host(&stream, &[8, 13])?;
    let buffer = array.into_buffer().into_device_buffer();
    assert_eq!(buffer.storage().allocation_id(), id);
    assert_eq!(buffer.to_host_vec(&stream)?, [8, 13]);
    Ok(())
}

#[test]
fn reuses_device_output_with_a_separate_validity_bitmap() -> TestResult {
    let context = CudaContext::new(0)?;
    let stream = context.new_stream()?;
    // SAFETY: The embedded bundle is compiled from the kernels module above.
    let module = unsafe { kernels::load(&context)? };
    let double = module.prepare_double(LaunchConfig1D::new(1, 32, 0))?;
    let masked = module.prepare_masked(LaunchConfig1D::new(1, 32, 0))?;

    let input = DeviceBuffer::from_host(&stream, &[3_i32, 5, 7])?;
    let bits = DeviceBuffer::from_host(&stream, &[0b1000_0000_u8, 0b0000_0010])?;
    let input = Array::<i32, CudaDeviceBuffer>::from_buffer(Values::from_device_buffer(input));
    let intermediate = DeviceBuffer::zeroed(&stream, input.len())?;
    let output = DeviceBuffer::zeroed(&stream, input.len() + 1)?;
    let (_, _, output) = module
        .double_async_owned(
            &double,
            input.into_buffer().into_device_buffer(),
            intermediate,
        )
        .then(|(_, values)| {
            module
                .masked_async_owned(&masked, values, bits, 7, output)
                .expect("three validity bits fit across the two bytes at offset seven")
        })
        .sync_on(&stream)?;
    assert_eq!(output.to_host_vec(&stream)?, [6, -1, 14, -2]);
    Ok(())
}

#[test]
fn empty_values_have_no_rows() -> TestResult {
    let context = CudaContext::new(0)?;
    let stream = context.new_stream()?;
    // SAFETY: The embedded bundle is compiled from the kernels module above.
    let module = unsafe { kernels::load(&context)? };
    let masked = module.prepare_masked(LaunchConfig1D::new(1, 32, 0))?;
    let input = Array::<i32, CudaDeviceBuffer>::from_buffer(Values::from_device_buffer(
        DeviceBuffer::zeroed(&stream, 0)?,
    ));
    assert!(input.is_empty());
    let bits = DeviceBuffer::zeroed(&stream, 0)?;
    let mut output = DeviceBuffer::zeroed(&stream, 1)?;
    module
        .masked_async(
            &masked,
            input.as_buffer().as_device_buffer(),
            &bits,
            0,
            &mut output,
        )?
        .sync_on(&stream)?;
    assert_eq!(output.to_host_vec(&stream)?, [-2]);
    Ok(())
}

#[test]
fn rejects_a_short_bitmap_before_launch() -> TestResult {
    let context = CudaContext::new(0)?;
    let stream = context.new_stream()?;
    // SAFETY: The embedded bundle is compiled from the kernels module above.
    let module = unsafe { kernels::load(&context)? };
    let masked = module.prepare_masked(LaunchConfig1D::new(1, 32, 0))?;
    let input = Array::<i32, CudaDeviceBuffer>::from_buffer(Values::from_device_buffer(
        DeviceBuffer::zeroed(&stream, 3)?,
    ));
    let bits = DeviceBuffer::zeroed(&stream, 1)?;
    let mut output = DeviceBuffer::zeroed(&stream, input.len())?;
    for offset in [6, usize::MAX] {
        assert!(matches!(
            module.masked_async(
                &masked,
                input.as_buffer().as_device_buffer(),
                &bits,
                offset,
                &mut output
            ),
            Err(LaunchContractError::SizeRequirementViolated { .. }
                | LaunchContractError::SizeRequirementOverflow { .. })
        ));
    }
    Ok(())
}
