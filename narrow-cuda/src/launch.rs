use crate::{Cuda, CudaView, DeviceSlice};
use cuda_core::{
    AllocationLease, CudaFunction, CudaStream, DeviceBuffer, DeviceCopy, DriverError,
    KernelLaunchContract, LaunchContractError, PreparedLaunch, completion, sys,
};
use narrow::{array::Array, fixed_size::FixedSize};
use std::collections::{BTreeMap, btree_map::Entry};

/// Runs a submission callback and waits for its stream to finish.
///
/// The callback must launch the prepared kernel on this stream. Register
/// all arrays and buffers with [`Arguments`] before submitting. Calling a
/// kernel that dereferences device descriptors remains unsafe.
/// A stream already capturing a graph is rejected before the callback.
/// Do not start a capture during submission.
///
/// An error after submission still requires a wait. If the wait fails or
/// the callback unwinds, cuda-core retains the function and leases until
/// it observes completion. If it cannot record a completion event, it
/// keeps the affected resource indefinitely. A retained lease can block
/// conflicting access on other streams even after a later successful wait.
///
/// A view cannot leave the callback, even when the owner outlives it.
///
/// ```compile_fail,E0521
/// use cuda_core::{CudaStream, KernelLaunchContract, LaunchContractError, PreparedLaunch};
/// use narrow::array::Array;
/// use narrow_cuda::{Cuda, launch};
///
/// fn escape<C: KernelLaunchContract>(stream: &CudaStream, kernel: &PreparedLaunch<C>,
///     array: &Array<i32, Cuda>) -> Result<(), LaunchContractError> {
///     let mut escaped = None;
///     launch(stream, kernel, |args| {
///         escaped = Some(args.read(array)?);
///         Ok(())
///     })?;
///     let _ = escaped.unwrap();
///     Ok(())
/// }
/// ```
pub fn launch<'env, C: KernelLaunchContract>(
    stream: &'env CudaStream,
    kernel: &PreparedLaunch<C>,
    submit: impl for<'scope> FnOnce(&mut Arguments<'scope, 'env>) -> Result<(), LaunchContractError>,
) -> Result<(), LaunchContractError> {
    kernel.validate_stream(stream)?;
    crate::check_stream(stream)?;
    let mut flight = Flight {
        stream,
        function: Some(kernel.function().clone()),
        leases: BTreeMap::new(),
    };
    let result = submit(&mut Arguments {
        flight: &mut flight,
    });
    stream.synchronize()?;
    flight.function.take();
    result
}

struct Flight<'env> {
    stream: &'env CudaStream,
    function: Option<CudaFunction>,
    leases: BTreeMap<usize, (bool, AllocationLease)>,
}

impl Flight<'_> {
    fn register<T>(&mut self, buffer: &DeviceBuffer<T>, write: bool) -> Result<(), DriverError> {
        let storage = buffer.storage();
        // cuda-core orders uses on one stream but cannot see aliases within a kernel.
        match self.leases.entry(storage.allocation_id()) {
            Entry::Occupied(entry) if write || entry.get().0 => {
                return Err(DriverError(sys::cudaError_enum_CUDA_ERROR_INVALID_VALUE));
            }
            Entry::Occupied(_) => {}
            Entry::Vacant(entry) => {
                entry.insert((write, storage.acquire(self.stream, write, false)?));
            }
        }
        Ok(())
    }
}

impl Drop for Flight<'_> {
    fn drop(&mut self) {
        if let Some(function) = self.function.take() {
            // Record per-lease events so other streams can see completion
            // without having to wait for cuda-core's retirement worker.
            for (_, lease) in std::mem::take(&mut self.leases).into_values() {
                let _ = lease.retain_until_complete(self.stream);
            }
            let _ = completion::retain_until_complete(function, self.stream);
        }
    }
}

/// Resources borrowed for a single [`launch`].
///
/// Multiple reads may share an allocation. An output reserves its entire
/// allocation, including any disjoint slices of that allocation.
/// A conflicting registration returns `CUDA_ERROR_INVALID_VALUE`.
pub struct Arguments<'scope, 'env> {
    flight: &'scope mut Flight<'env>,
}

impl<'scope, 'env> Arguments<'scope, 'env> {
    /// Borrows a typed array and acquires read access to all its buffers.
    pub fn read<T: FixedSize + DeviceCopy>(
        &mut self,
        array: &'env Array<T, Cuda>,
    ) -> Result<Array<T, CudaView<'scope>>, DriverError> {
        let buffer = &array.as_buffer().0;
        self.flight.register(buffer, false)?;
        Ok(Array::from_buffer(DeviceSlice::new(buffer)))
    }

    /// Registers an exclusive output for the same launch.
    ///
    /// ```compile_fail,E0499
    /// use cuda_core::{DeviceBuffer, DriverError};
    /// use narrow_cuda::Arguments;
    ///
    /// fn overlap<'s, 'env>(args: &mut Arguments<'s, 'env>, data: &'env mut DeviceBuffer<i32>)
    ///     -> Result<(), DriverError>
    /// {
    ///     let _first = args.output(data)?;
    ///     let _second = args.output(data)?;
    ///     Ok(())
    /// }
    /// ```
    pub fn output<T>(
        &mut self,
        buffer: &'env mut DeviceBuffer<T>,
    ) -> Result<Output<'scope, T>, DriverError> {
        self.flight.register(buffer, true)?;
        Ok(Output(buffer))
    }
}

/// A kernel output bound to its registered allocation for this launch.
pub struct Output<'scope, T>(&'scope mut DeviceBuffer<T>);

impl<'scope, T> Output<'scope, T> {
    /// Passes this output to a generated cuda-oxide launcher.
    ///
    /// # Safety
    /// Pass the returned reference directly to the prepared kernel on the
    /// registered stream. Replacing the buffer would leave the lease on a
    /// different allocation.
    pub unsafe fn into_buffer(self) -> &'scope mut DeviceBuffer<T> {
        self.0
    }
}
