//! An application's kernels and launch code, using only the public storage API.

#![cfg(narrow_cuda_tests)]

use cuda_core::{CudaContext, DeviceBuffer, LaunchConfig1D, LaunchContractError};
use cuda_host::{cuda_async::device_operation::DeviceOp, cuda_module};
use narrow::{
    array::Array,
    bitmap::{Bitmap, BitmapError},
    buffer::{BufferStorage, SliceBuffer},
    collection::Collection,
    layout::{boolean::Boolean, fixed_size_primitive::FixedSizePrimitive},
    length::Length,
    nullability::Nullable,
    validity::Validity,
};
use narrow_cuda::{CudaDeviceBuffer, DeviceAllocation, Values, ValuesErrorKind};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn flags<B: BufferStorage>(
    bytes: B::For<u8>,
    mask: B::For<u8>,
    rows: usize,
    value_offset: usize,
    validity_offset: usize,
) -> Boolean<Nullable, B> {
    let values = Bitmap::<B>::from_parts(bytes, rows, value_offset);
    let validity = Bitmap::<B>::from_parts(mask, rows, validity_offset);
    Boolean::from_buffer(Validity::from_parts(values, validity))
}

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

    #[kernel]
    #[launch_bounds(32)]
    #[launch_contract(
        domain = 1,
        block = (32, 1, 1),
        requires = (value_offset + n <= bytes.len() * 8, validity_offset + n <= mask.len() * 8)
    )]
    pub fn packed(
        bytes: &[u8],
        mask: &[u8],
        n: usize,
        value_offset: usize,
        validity_offset: usize,
        mut out: DisjointSlice<i32>,
    ) {
        let lane = thread::index_1d();
        let i = lane.get();
        let rows = flags::<SliceBuffer>(bytes, mask, n, value_offset, validity_offset);
        if let Some(dst) = out.get_mut(lane) {
            *dst = match rows.view(i) {
                Some(Some(true)) => 1,
                Some(Some(false)) => 0,
                Some(None) => -1,
                None => -2,
            };
        }
    }
}

#[test]
fn packed_booleans_share_a_layout_on_host_and_device() -> TestResult {
    let context = CudaContext::new(0)?;
    let stream = context.new_stream()?;
    // SAFETY: The embedded bundle is compiled from the kernels module above.
    let module = unsafe { kernels::load(&context)? };
    let packed = module.prepare_packed(LaunchConfig1D::new(1, 32, 0))?;
    let bytes = [0x80_u8, 0x04];
    let bits = [0b1010_u8];
    let cpu = flags::<SliceBuffer>(&bytes, &bits, 3, 7, 1);
    assert_eq!(
        cpu.iter_views().collect::<Vec<_>>(),
        [Some(true), None, Some(false)]
    );

    let values = DeviceBuffer::from_host(&stream, &bytes)?;
    let mask = DeviceBuffer::from_host(&stream, &bits)?;
    let rows = flags::<CudaDeviceBuffer>(
        DeviceAllocation::from_device_buffer(values),
        DeviceAllocation::from_device_buffer(mask),
        cpu.len(),
        7,
        1,
    );
    let (values, mask) = rows.as_buffer().as_parts();
    let mask = mask.unwrap();
    let mut out = DeviceBuffer::zeroed(&stream, rows.len() + 1)?;
    module
        .packed_async(
            &packed,
            values.as_buffer().as_device_buffer(),
            mask.as_buffer().as_device_buffer(),
            rows.len(),
            values.bit_offset(),
            mask.bit_offset(),
            &mut out,
        )?
        .sync_on(&stream)?;
    assert_eq!(out.to_host_vec(&stream)?, [1, -1, 0, -2]);
    Ok(())
}

#[test]
fn invalid_bitmap_can_reuse_the_same_device_allocation() -> TestResult {
    let context = CudaContext::new(0)?;
    let stream = context.new_stream()?;
    let bytes = DeviceBuffer::from_host(&stream, &[0x80_u8])?;
    let id = bytes.storage().allocation_id();
    let bytes = DeviceAllocation::from_device_buffer(bytes);
    type Bits = Bitmap<CudaDeviceBuffer>;
    let error = Bits::try_from_parts_recover(bytes, 2, 7)
        .err()
        .expect("only one bit remains");
    let (bytes, len, offset) = error.into_parts();
    assert_eq!((len, offset), (2, 7));
    let mask = Bits::try_from_parts_recover(bytes, len, 6)?;
    assert_eq!(
        mask.as_buffer()
            .as_device_buffer()
            .storage()
            .allocation_id(),
        id
    );
    Ok(())
}

#[test]
fn wraps_and_recovers_the_same_allocation() -> TestResult {
    let context = CudaContext::new(0)?;
    let stream = context.new_stream()?;
    let buffer = DeviceBuffer::from_host(&stream, &[3_i64, 5])?;
    let id = buffer.storage().allocation_id();
    let mut array = Array::<_, CudaDeviceBuffer>::from_buffer(Values::from_device_buffer(buffer));
    assert_eq!(array.len(), 2);
    let raw = array.as_buffer().as_layout().as_buffer();
    assert_eq!(raw.as_device_buffer().storage().allocation_id(), id);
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
            let column = Values::try_from_parts(values, bits, 7).expect("valid kernel output");
            let (values, bitmap) = column.into_parts();
            let (bits, offset) = bitmap.expect("explicit bitmap");
            module
                .masked_async_owned(&masked, values, bits, offset, output)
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
        let layout = column.as_layout();
        let (data, mask) = layout.as_buffer().as_parts();
        assert_eq!(data.as_device_buffer().storage().allocation_id(), value_id);
        assert_eq!(mask.unwrap().bit_offset(), offset);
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
    assert!(
        input
            .as_buffer()
            .as_layout()
            .as_buffer()
            .as_parts()
            .1
            .is_none()
    );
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
        let value_id = values.storage().allocation_id();
        let bitmap_id = bits.storage().allocation_id();
        let column = Values::try_from_parts(values, bits, 5);
        let failure = column.err().expect("two contexts");
        assert_eq!(failure.kind(), ValuesErrorKind::ContextMismatch);
        let (values, bits, offset) = failure.into_parts();
        assert_eq!(values.context(), &primary);
        assert_eq!(bits.context(), &secondary);
        assert_eq!(values.storage().allocation_id(), value_id);
        assert_eq!(bits.storage().allocation_id(), bitmap_id);
        assert_eq!(offset, 5);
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
