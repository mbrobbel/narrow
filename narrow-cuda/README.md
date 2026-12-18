# narrow-cuda

Use a Narrow array as a read-only input to a cuda-oxide kernel. The
application supplies the kernel and its output buffer. This library copies
the array to device memory and keeps that memory alive while the kernel
reads it.

## Pass an array to a kernel

Upload once and reuse the resulting `Array<i64, Cuda>` across launches.
The host array can be dropped as soon as the upload returns.

```rust
let values = [3_i64, 5].into_iter().collect::<Array<i64>>();
let input = Cuda::upload(&stream, &values)?;
drop(values);

launch(&stream, &prepared, |args| {
    let rows = args.read(&input)?;
    let out = args.output(&mut output)?;
    unsafe { module.read(&stream, &prepared, rows, out.into_buffer()) }
})?;
```

The kernel receives a borrowed `Array<i64, CudaView<'_>>`. On the GPU,
`Rows::new` turns its device address and length into a Narrow array backed
by a slice. A read past the end returns `None`.

```rust
#[kernel]
#[launch_bounds(32)]
#[launch_contract(domain = 1, block = (32, 1, 1))]
pub unsafe fn read<'a>(input: Array<i64, CudaView<'a>>, mut out: DisjointSlice<i64>) {
    let lane = thread::index_1d();
    let i = lane.get();
    if let Some(dst) = out.get_mut(lane) {
        let rows = unsafe { Rows::new(&input) };
        *dst = rows.view(i).unwrap_or(-1);
    }
}
```

See [the integration tests](tests/gpu.rs) for module loading, launch
configuration and a kernel that reads two arrays.

## Ownership and synchronization

- `Cuda::upload` copies the first `source.len()` values from the backing
  slice. It accepts ordinary and pinned memory. The stream selects the
  context. The blocking copy uses the default stream of that context.
- cuda-oxide passes the array descriptor by value. `launch` holds the
  underlying allocation until the stream finishes, even when the callback
  returns an error. Multiple inputs can read one array. Each output
  requires exclusive access to its entire allocation.
- Declare kernels using `Rows::new` as `unsafe fn`. Submit the prepared
  kernel on the registered stream with the registered arguments. Pass
  `out.into_buffer()` directly to the launcher. Keep inputs readable and
  unchanged until completion. Use these operations outside graph capture.
- If the callback unwinds or a wait fails, cuda-core records completion
  events. Failure to record an event can retain a resource and block
  conflicting access on other streams indefinitely.

## Supported types

GPU reads support non-nullable integers through 64 bits, `isize`, `usize`,
`f32` and `f64`. Host uploads accept `i128` and `u128` too. The pinned
backend cannot yet compile the 128-bit discriminant of the `Option<T>`
returned by `Rows::view` for those two types.

## Build and test

This experimental crate has its own Cargo workspace. Building Narrow
from the repository root requires no CUDA installation.

Use the [pinned Rust toolchain](rust-toolchain.toml), the CUDA 13 toolkit
including cuRAND development headers, and Clang with its resource headers
and libclang. For nonstandard installations, set `CUDA_HOME` to the toolkit
root and `LIBCLANG_PATH` to the directory containing libclang.

Run the following commands from `narrow-cuda/`. `cargo test` runs the
host tests and doctests. To also run [the GPU tests](tests/gpu.rs),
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

## Use in an application

For an application next to the Narrow checkout, depend on `narrow` at
`../narrow` and `narrow-cuda` at `../narrow/narrow-cuda`. Use the same Rust
toolchain and add `cuda-core`, `cuda-host` and `cuda-device` as dependencies
at the revision in [Cargo.toml](Cargo.toml) so the kernel and adapter
share types.

Build and run the application with `cargo oxide run`. For a host-only
type check, the pinned kernel crates need unstable compiler features.
Enable them just for those crates with
`RUSTC_BOOTSTRAP=cuda_device,cuda_macros,cuda_host cargo check`.
