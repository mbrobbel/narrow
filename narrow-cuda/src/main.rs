use cuda_core::{CudaContext, DeviceBuffer, LaunchConfig1D};
use cuda_host::cuda_module;
use narrow::{array::Array, buffer::SliceBuffer, layout::fixed_size_primitive::FixedSizePrimitive};
use narrow_cuda::{Cuda, CudaView, Rows, launch};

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
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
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
    println!("{} sums matched across three launches", 3 * N);
    Ok(())
}
