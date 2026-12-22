# narrow-cuda

Use a CUDA device buffer as the storage for a Narrow array. An application
can wrap an allocation it already owns, including the output of a previous
kernel. The application controls transfers, streams and synchronization.

## On the host

`Array<i32, CudaDeviceBuffer>` owns a `DeviceBuffer<i32>` and exposes its length in rows.
Wrapping and unwrapping move the handle without copying data.

```rust
use cuda_host::cuda_async::device_operation::DeviceOp;
use narrow::array::Array;
use narrow_cuda::{CudaDeviceBuffer, Values};

let input = Array::<i32, CudaDeviceBuffer>::from_buffer(Values::from_device_buffer(buffer));
module
    .double_async(&prepared, input.as_buffer().as_device_buffer(), &mut output)
    .sync_on(&stream)?;
let buffer = input.into_buffer().into_device_buffer();
```

For an untyped allocation, specify the scalar at allocation time
(`DeviceBuffer::<i32>::zeroed(&stream, rows)?`) or when wrapping it
(`Array::<i32, CudaDeviceBuffer>::from_buffer(...)`). Rust can infer the item from a
typed buffer, but a later kernel argument alone may leave it ambiguous.

Allocate the buffers in the same context as the module and stream.
With the `async` feature on `cuda-host`, the generated launcher returns a
device operation. cuda-rust tracks the module and buffer accesses through
completion. Here `sync_on` submits the operation and waits. Use `then` to
chain operations on one stream before waiting.

## Nullable columns

`Array<Option<i32>, CudaDeviceBuffer>` keeps the values in a `DeviceBuffer<i32>`.
Initialize every element, including null rows, since `view` reads the value
before applying the validity bitmap. The bitmap packs eight rows per byte.
Three rows starting at bit 7 use the last bit of the first byte and the
first two bits of the next.

```rust
let column = Values::try_from_parts(values, bits, 7)?;
let input = Array::<Option<i32>, CudaDeviceBuffer>::from_buffer(column);

let column = input.as_buffer();
let (bits, offset) = column.validity().expect("explicit bitmap");
module
    .masked_async(&masked, column.as_device_buffer(), bits, offset, &mut output)?
    .sync_on(&stream)?;

let (values, validity) = input.into_buffer().into_parts();
```

Construction checks that both buffers belong to the same CUDA context
and that the bitmap covers every row. It reads only buffer metadata.
The launcher tracks each buffer separately. If construction fails,
`error.kind()` gives the reason and `error.into_parts()` returns both
buffers and the original offset for a retry.

For an all-valid column, `Values::from_values(values)` omits the bitmap.
`validity()` then returns `None` and the application can pass just the
values to a kernel such as `double`.

## Sharing layout code

`column.as_layout()` borrows the underlying Narrow `FixedSizePrimitive`.
Code that only needs the buffer handles, length or bit offset can work
with any `BufferStorage`, including device memory.

```rust
use narrow::{
    buffer::BufferStorage, layout::fixed_size_primitive::FixedSizePrimitive,
    nullability::Nullable,
};

fn validity_offset<B: BufferStorage>(
    rows: &FixedSizePrimitive<i32, Nullable, B>,
) -> Option<usize> {
    let (_, bitmap) = rows.as_buffer().as_parts();
    bitmap.map(|bits| bits.bit_offset())
}

let (bits, offset) = validity.expect("explicit bitmap");
let column = Values::try_from_parts(values, bits, offset)?;
assert_eq!(validity_offset(column.as_layout()), Some(7));
```

For a single physical buffer, wrap a `DeviceBuffer<T>` in
`DeviceAllocation<T>`. The [packed Boolean example](tests/gpu.rs) uses
one function to build a `Boolean<Nullable, B>` from two bitmaps on the
CPU, on the host with CUDA allocations, and inside a kernel with slices.
When assembling layouts directly, choose buffers from the same CUDA
context and use `Bitmap::try_from_parts_recover` to retain the allocation
on a bad range. The typed numeric `Values` constructor checks the context
and returns both buffers on failure.

## In the kernel

cuda-oxide passes the input buffer as a slice. Borrow that slice as a
Narrow array to read rows directly in device memory.

```rust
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
```

The [integration tests](tests/gpu.rs) show the imports and launch setup.
The `masked` kernel combines the values, bitmap and bit offset to read
nullable rows. Its launch contract checks the bitmap's capacity before
submitting work.

## Supported types

`Array<I, CudaDeviceBuffer>` supports numeric primitives and their nullable
variants. The host can wrap `i128` and `u128` buffers, but the pinned
compiler cannot yet generate device code for the `Option<T>` returned by
`view` on those two types.

## Build and test

This experimental crate has its own Cargo workspace. Building Narrow
from the repository root requires no CUDA installation.

Use the [pinned Rust toolchain](rust-toolchain.toml), the CUDA 13 toolkit
including cuRAND development headers, and Clang with its resource headers
and libclang. For nonstandard installations, set `CUDA_HOME` to the toolkit
root and `LIBCLANG_PATH` to the directory containing libclang.

Run the following commands from `narrow-cuda/`. `cargo test` checks the
host API through doctests. To also run [the GPU tests](tests/gpu.rs),
install the matching
[cuda-oxide toolchain](https://github.com/NVIDIA/cuda-rust/pull/1982)
and use a compatible NVIDIA GPU.

```sh
cargo install --locked --git https://github.com/mbrobbel/cuda-rust.git \
    --rev 0dec1d50463b36dc9b6de4edd6bb2f51d319be9d cargo-oxide
cargo oxide test
```

Using `--manifest-path` from the repository root skips the
[cuda-oxide configuration](.cargo/cuda-oxide.toml) that enables the kernels
and their test dependencies. That command reports zero GPU tests.

The pinned test compiler targets `sm_80` by default for these kernels.
On a Turing GPU, use `cargo oxide test --arch sm_75`.

The [test profile](Cargo.toml) builds `narrow` at optimization level 2
and disables incremental compilation for that dependency. The pinned backend
otherwise fails to compile the panic message in `Bitmap::from_parts`.

## Use in an application

For an application next to the Narrow checkout, depend on `narrow` at
`../narrow` and `narrow-cuda` at `../narrow/narrow-cuda`. Use the same Rust
toolchain and add `cuda-core`, `cuda-host` and `cuda-device` as dependencies
at the revision in [Cargo.toml](Cargo.toml) so the kernel and adapter
share types. Enable the `async` feature of `cuda-host` for the launchers
used here.

Build and run the application with `cargo oxide run`. For a host-only
type check, the pinned kernel crates need unstable compiler features.
Enable them just for those crates with
`RUSTC_BOOTSTRAP=cuda_device,cuda_macros,cuda_host cargo check`.

If you use `Bitmap::from_parts` in your own GPU tests, copy the
`[profile.test.package.narrow]` section into your workspace's root
`Cargo.toml`. Cargo ignores profile settings in dependencies.
