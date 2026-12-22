//! An application's kernels and launch code, using only the public storage API.

#![cfg(narrow_cuda_tests)]

use cuda_core::{CudaContext, DeviceBuffer, LaunchConfig1D, LaunchContractError};
use cuda_host::{cuda_async::device_operation::DeviceOp, cuda_module};
use narrow::{
    array::Array,
    bitmap::{Bitmap, BitmapError},
    buffer::SliceBuffer,
    collection::Collection,
    layout::fixed_size_primitive::FixedSizePrimitive,
    length::Length,
    validity::Validity,
};
use narrow_cuda::{CudaDeviceBuffer, Values, ValuesErrorKind};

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
    let mut array = Array::<_, CudaDeviceBuffer>::from_buffer(Values::from_device_buffer(buffer));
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
fn nullable_values_keep_their_bitmap_and_offset() -> TestResult {
    let context = CudaContext::new(0)?;
    let stream = context.new_stream()?;
    // SAFETY: The embedded bundle is compiled from the kernels module above.
    let module = unsafe { kernels::load(&context)? };
    let masked = module.prepare_masked(LaunchConfig1D::new(1, 32, 0))?;

    for (values, bitmap, offset, expected) in [
        (&[][..], &[][..], 0, &[-2][..]),
        (&[3_i32, 5, 7], &[0x80_u8, 0x02], 7, &[3, -1, 7, -2]),
    ] {
        let rows = values.len();
        let values = DeviceBuffer::from_host(&stream, values)?;
        let bits = DeviceBuffer::from_host(&stream, bitmap)?;
        let value_id = values.storage().allocation_id();
        let bitmap_id = bits.storage().allocation_id();
        let input = Array::<Option<i32>, CudaDeviceBuffer>::from_buffer(Values::try_from_parts(
            values, bits, offset,
        )?);
        assert_eq!(input.len(), rows);

        let column = input.as_buffer();
        let (bits, start) = column.validity().unwrap();
        let mut output = DeviceBuffer::zeroed(&stream, input.len() + 1)?;
        module
            .masked_async(&masked, column.as_device_buffer(), bits, start, &mut output)?
            .sync_on(&stream)?;
        assert_eq!(output.to_host_vec(&stream)?, expected);

        let (values, validity) = input.into_buffer().into_parts();
        let (bits, start) = validity.unwrap();
        assert_eq!(values.storage().allocation_id(), value_id);
        assert_eq!(bits.storage().allocation_id(), bitmap_id);
        assert_eq!(start, offset);
    }
    Ok(())
}

#[test]
fn all_valid_needs_no_bitmap() -> TestResult {
    let context = CudaContext::new(0)?;
    let stream = context.new_stream()?;
    let values = DeviceBuffer::from_host(&stream, &[3_i64, 5])?;
    let id = values.storage().allocation_id();
    let input = Array::<_, CudaDeviceBuffer>::from_buffer(Values::from_values(values));
    assert_eq!(input.len(), 2);
    assert!(input.as_buffer().validity().is_none());
    let (values, validity) = input.into_buffer().into_parts();
    assert!(validity.is_none());
    assert_eq!(values.storage().allocation_id(), id);
    Ok(())
}

#[test]
fn checks_bitmap_capacity_at_construction() -> TestResult {
    let context = CudaContext::new(0)?;
    let stream = context.new_stream()?;
    for (rows, offset, fits) in [
        (3, 5, true),
        (3, 6, false),
        (0, 8, true),
        (0, 9, false),
        (3, usize::MAX, false),
    ] {
        let values = DeviceBuffer::<i32>::zeroed(&stream, rows)?;
        let bits = DeviceBuffer::zeroed(&stream, 1)?;
        let ids = (
            values.storage().allocation_id(),
            bits.storage().allocation_id(),
        );
        let result = Values::try_from_parts(values, bits, offset);
        if fits {
            result?;
        } else {
            let error = BitmapError::OutOfBounds {
                offset,
                bits: rows,
                bytes: 1,
            };
            let failure = result.err().expect("invalid bitmap range");
            assert_eq!(failure.kind(), ValuesErrorKind::InvalidBitmap(error));
            let (values, bits, original) = failure.into_parts();
            assert_eq!(original, offset);
            assert_eq!(
                (
                    values.storage().allocation_id(),
                    bits.storage().allocation_id()
                ),
                ids
            );
            Values::try_from_parts(values, bits, 0)?;
        }
    }
    Ok(())
}

#[test]
fn buffers_must_share_a_cuda_context() -> TestResult {
    use cuda_core::{IntoResult, sys};

    use std::{ptr, sync::Arc};

    struct Secondary(usize);

    impl Drop for Secondary {
        fn drop(&mut self) {
            // SAFETY: The final context reference was released, including deferred frees.
            unsafe { sys::cuCtxDestroy_v2(ptr::with_exposed_provenance_mut(self.0)) };
        }
    }

    let primary = CudaContext::new(0)?;
    let stream = primary.new_stream()?;
    // Two handles to the same primary context must compare equal.
    let other_handle = CudaContext::new(0)?;
    let values = DeviceBuffer::<i32>::zeroed(&stream, 3)?;
    let bits = DeviceBuffer::zeroed(&other_handle.default_stream(), 1)?;
    Values::try_from_parts(values, bits, 0)?;

    let device = primary.cu_device();
    let mut mode = 0;
    let attribute = sys::CUdevice_attribute_enum_CU_DEVICE_ATTRIBUTE_COMPUTE_MODE;
    // SAFETY: The primary context supplies a valid device and mode is writable.
    unsafe { sys::cuDeviceGetAttribute(&mut mode, attribute, device) }.result()?;
    if mode == sys::CUcomputemode_enum_CU_COMPUTEMODE_EXCLUSIVE_PROCESS as i32 {
        // Only one context can exist on this device.
        return Ok(());
    }

    let mut raw = ptr::null_mut();
    // SAFETY: The device is initialized. Null parameters create a regular context.
    unsafe { sys::cuCtxCreate_v4(&mut raw, ptr::null_mut(), 0, device) }.result()?;
    let owner = Arc::new(Secondary(raw.expose_provenance()));
    // SAFETY: The owner retains this context on device 0 through deferred buffer retirement.
    let secondary = unsafe { CudaContext::borrow_with_owner(raw.cast(), device, 0, owner) };
    let other_stream = secondary.new_stream()?;
    for rows in [0, 3] {
        let values = DeviceBuffer::<i32>::zeroed(&stream, rows)?;
        let bits = DeviceBuffer::zeroed(&other_stream, 1)?;
        let column = Values::try_from_parts(values, bits, 0);
        let failure = column.err().expect("two contexts");
        assert_eq!(failure.kind(), ValuesErrorKind::ContextMismatch);
        let (values, bits, offset) = failure.into_parts();
        assert_eq!(values.context(), &primary);
        assert_eq!(bits.context(), &secondary);
        assert_eq!(offset, 0);
    }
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
