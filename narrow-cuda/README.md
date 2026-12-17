# narrow-cuda

Read non-nullable numeric Narrow arrays in cuda-oxide kernels. This
experimental crate has its own Cargo workspace and toolchain. Building
Narrow from the repository root requires no CUDA installation.

GPU reads work with signed and unsigned integers through 64 bits, `isize`,
`usize`, `f32` and `f64`. Host uploads also accept `i128` and `u128`, but
the pinned cuda-oxide backend cannot yet compile the 128-bit discriminant
of the `Option<T>` returned by `Rows::view` for those types.

## Run the example

On Linux with a compatible NVIDIA driver, rustup and Pixi, run the
following command from this directory.

```sh
./run.sh
```

The script uses Pixi for the CUDA 13 toolkit and Clang unless you set
`CUDA_HOME` to an existing installation and provide Clang separately.
It installs `cargo-oxide` under `target/` and forwards arguments to
`cargo oxide run`. Use `./run.sh --arch sm_120` to select an architecture
or `./run.sh --bin checks` to exercise integer reads, empty inputs and
error recovery on the GPU.

The CUDA crates and launcher use the same pinned revision of the
[Rust 1.100.1 port](https://github.com/NVIDIA/cuda-rust/pull/1982).
The compiler backend uses Rust internals. For plain Cargo builds, this
workspace enables `RUSTC_BOOTSTRAP` for `cuda-device`, `cuda-macros` and
`cuda-host`. The `cargo oxide` tool enables it for the entire CUDA build.

## Use in another application

For an application next to the Narrow checkout, add these dependencies
and copy the three `cuda-*` entries from [Cargo.toml](Cargo.toml).
Use the same paths and Git revisions throughout the application so Cargo
resolves one copy of each crate.

```toml
[dependencies]
narrow = { path = "../narrow" }
narrow-cuda = { path = "../narrow/narrow-cuda" }
```

Copy [rust-toolchain.toml](rust-toolchain.toml) and the environment
settings from [.cargo/config.toml](.cargo/config.toml) into your own
workspace. Cargo does not inherit them from a dependency. You can copy
[run.sh](run.sh) alongside your manifest to build and run your kernel.
For plain `cargo check`, make the CUDA toolkit and libclang available
in your shell as well.

## Read an array

The [addition example](src/main.rs) uploads an owned array and a borrowed
slice, drops the host inputs and runs three launches over the same device
allocations.

1. `Cuda::upload(&stream, &source)` copies the first `source.len()` values
   of the backing slice to an `Array<T, Cuda>`. The stream selects the
   CUDA context. The synchronous copy accepts ordinary and pinned host
   memory and runs on the context's default stream. It may wait for
   other work in that context.
2. Inside `launch`, `args.read(&array)` borrows the allocation as an
   `Array<T, CudaView<'_>>`. Register an ordinary `DeviceBuffer` output
   with `args.output(&mut output)`.
3. Inside the kernel, `unsafe { Rows::new(&input) }` makes the data
   accessible on the device. `rows.view(i)` returns `None` out of bounds.

cuda-oxide treats the array descriptor as a scalar argument. Check any
required lengths before the launch or handle missing rows in the kernel.

Declare a kernel that calls `Rows::new` as `unsafe fn` so cuda-oxide makes
its launcher unsafe too. Submit the prepared kernel on the registered
stream with the registered allocations. Pass each output directly to the
launcher with `out.into_buffer()`. The device must be able to read every
input unchanged until completion.

Multiple arguments can read one array. Each output needs exclusive access
to its entire allocation, even when two handles refer to disjoint regions.

Use these synchronous operations outside CUDA graph capture.
`launch` holds the function and allocation leases while it waits for the
stream, including earlier work. It also waits if the callback returns an
error. If the callback unwinds or the wait fails, cuda-core retains the
resources until completion can be established. If recording a completion
event fails, the affected resource can stay allocated and block conflicting
access on other streams indefinitely.
