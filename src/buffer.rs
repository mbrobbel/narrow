//! Contiguous storage for fixed-size items.

extern crate alloc;

use alloc::alloc::Global;
#[cfg(target_has_atomic = "ptr")]
use alloc::sync::Arc;
use alloc::{boxed::Box, rc::Rc, vec::Vec};
use core::{alloc::Allocator, borrow::Borrow, fmt, marker::PhantomData};

use crate::{collection::Collection, fixed_size::FixedSize, length::Length};

/// Constructor for contiguous [`Collection`]s of [`FixedSize`] items.
///
/// Arrow describes buffer contents, not how those buffers are owned. `Buffer`
/// keeps layout types independent of ownership by mapping each element type
/// `T` to a concrete contiguous collection through [`Buffer::For`].
///
/// # Examples
///
/// ```
/// use narrow::buffer::{Buffer, VecBuffer};
///
/// let values: <VecBuffer as Buffer>::For<u16> = vec![1, 2];
/// assert_eq!(values, [1, 2]);
/// ```
pub trait Buffer: Default {
    /// Allocator handle for layouts with no backing buffers, such as
    /// [`Nulls`](crate::layout::null::Nulls). Use the same handle as the
    /// offsets buffer for lists of nulls. Storage without allocator-aware
    /// construction can use `()`.
    type Alloc;

    /// The [`Collection`] with [`FixedSize`] items.
    /// Can be borrowed as a contiguous slice of `T`.
    type For<T: FixedSize>: Borrow<[T]> + Collection<Owned = T>;
}

/// Contiguous storage for [`FixedSize`] items with a known length.
///
/// A buffer can live in memory that the current processor cannot read. Its
/// length still lets [`Bitmap`](crate::bitmap::Bitmap) check that a range of
/// bits fits in the buffer.
///
/// Every [`Buffer`] implements this trait with the same backing storage.
/// Use `B: BufferStorage` to assemble buffers and `B: Buffer` to read them.
/// The latter bound suffices for both operations. Specifying both bounds
/// can hide the equality of the two `For` types from the compiler.
///
/// # Examples
///
/// ```
/// use narrow::{
///     bitmap::Bitmap, buffer::{Buffer, BufferStorage, SliceBuffer},
///     collection::Collection, length::Length,
/// };
///
/// fn mask<B: BufferStorage>(bytes: B::For<u8>, bits: usize) -> Bitmap<B> {
///     Bitmap::from_parts(bytes, bits, 0)
/// }
///
/// fn first<B: Buffer>(mask: &Bitmap<B>) -> Option<bool> {
///     mask.owned(0)
/// }
///
/// let bits = mask::<SliceBuffer>(&[1], 3);
/// assert_eq!(bits.len(), 3);
/// assert_eq!(first(&bits), Some(true));
/// ```
///
/// Reading a bit requires access to the underlying bytes.
///
/// ```compile_fail,E0599
/// use narrow::{bitmap::Bitmap, buffer::BufferStorage, collection::Collection};
///
/// fn read<B: BufferStorage>(bits: &Bitmap<B>) -> Option<bool> {
///     bits.view(0)
/// }
/// ```
pub trait BufferStorage {
    /// Contiguous storage of `T`. Its [`Length`] counts elements of `T`.
    type For<T: FixedSize>: Length;

    /// Returns the number of contiguous elements available to a layout.
    ///
    /// The default uses [`Length::len`]. For a [`Buffer`] this is always the
    /// length of the borrowed slice, even if the collection reports a
    /// different length.
    fn buffer_len<T: FixedSize>(buffer: &Self::For<T>) -> usize {
        buffer.len()
    }
}

impl<S: Buffer> BufferStorage for S {
    type For<T: FixedSize> = S::For<T>;

    fn buffer_len<T: FixedSize>(buffer: &Self::For<T>) -> usize {
        buffer.borrow().len()
    }
}

/// A [`Buffer`] whose collections are empty by default.
///
/// Layouts and [`Array`](crate::array::Array)s implement [`Default`] only for
/// this storage, so their default value never has items. Implementations
/// must make [`Default`] of every [`Buffer::For`] collection return an empty
/// collection.
///
/// [`ArrayBuffer`] does not implement this trait, because its collections
/// always hold `N` values.
///
/// # Examples
///
/// ```
/// use narrow::{array::Array, buffer::ArcBuffer, length::Length};
///
/// let values = Array::<i32, ArcBuffer>::default();
/// assert!(values.is_empty());
/// ```
pub trait EmptyBuffer: Buffer {}

/// Immutable access to a backing buffer or collection.
///
/// Layout wrappers intentionally hide their representation during ordinary
/// collection access. This trait provides a uniform escape hatch for
/// interoperability code that needs the exact Arrow backing buffer.
///
/// # Examples
///
/// ```
/// use narrow::{array::Array, buffer::BufferRef, length::Length};
///
/// let values = [1, 2].into_iter().collect::<Array<i32>>();
/// assert_eq!(values.buffer_ref().len(), 2);
/// ```
pub trait BufferRef {
    /// Backing buffer or collection.
    type Buffer: Collection;

    /// Returns the backing buffer or collection.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::{array::Array, buffer::BufferRef, length::Length};
    ///
    /// let values = [1, 2].into_iter().collect::<Array<i32>>();
    /// assert_eq!(values.buffer_ref().len(), 2);
    /// ```
    fn buffer_ref(&self) -> &Self::Buffer;
}

/// Fixed-length array storage.
///
/// Stores a statically known number of values inline, which is useful when the
/// complete buffer size belongs in the type and no allocation is desired.
///
/// # Examples
///
/// ```
/// use narrow::buffer::{ArrayBuffer, Buffer};
///
/// let values: <ArrayBuffer<2> as Buffer>::For<u16> = [1, 2];
/// assert_eq!(values.len(), 2);
/// ```
///
/// Its collections always hold exactly `N` values, so it is not an
/// [`EmptyBuffer`] and arrays using it have no [`Default`]:
///
/// ```compile_fail,E0599
/// use narrow::{array::Array, buffer::ArrayBuffer};
///
/// let values = Array::<i32, ArrayBuffer<4>>::default();
/// ```
///
/// ```compile_fail,E0599
/// use narrow::{array::Array, buffer::ArrayBuffer};
///
/// let values = Array::<Option<bool>, ArrayBuffer<1>>::default();
/// ```
///
/// ```compile_fail,E0599
/// use narrow::{array::Array, buffer::ArrayBuffer};
///
/// let values = Array::<[i32; 2], ArrayBuffer<3>>::default();
/// ```
///
/// ```compile_fail,E0599
/// use narrow::{array::Array, buffer::ArrayBuffer};
///
/// let values = Array::<(), ArrayBuffer<3>>::default();
/// ```
#[derive(Clone, Copy, Default, Debug)]
pub struct ArrayBuffer<const N: usize>;
impl<const N: usize> Buffer for ArrayBuffer<N> {
    type Alloc = Global;
    type For<T: FixedSize> = [T; N];
}

/// Implements the marker traits of a storage type that selects an allocator
/// type `A`, without requiring anything of `A`.
macro_rules! allocator_marker {
    ($storage:ident) => {
        impl<A> Clone for $storage<A> {
            fn clone(&self) -> Self {
                *self
            }
        }
        impl<A> Copy for $storage<A> {}
        impl<A> Default for $storage<A> {
            fn default() -> Self {
                Self(PhantomData)
            }
        }
        impl<A> fmt::Debug for $storage<A> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(stringify!($storage))
            }
        }
    };
}

/// Growable vector storage.
///
/// The default backing store is `Vec<T, Global>`. To select an allocator
/// for all buffers in an array, pass it to the `_in` constructors of
/// [`CollectionAllocIn`](crate::collection::CollectionAllocIn). Nested layouts
/// clone the handle for sibling buffers. Pass `&A` to share one instance.
///
/// For global vectors, `collect()` can reuse an owned input vector's allocation.
/// `from_iter_in` builds a new vector with the supplied allocator. Owned rows
/// read from a list array are still ordinary `Vec<T>` values.
///
/// # Examples
///
/// ```
/// use narrow::buffer::{Buffer, VecBuffer};
///
/// let values: <VecBuffer as Buffer>::For<u16> = vec![1, 2];
/// assert_eq!(values.len(), 2);
/// ```
///
/// ```
/// use narrow::{array::Array, buffer::VecBuffer, collection::{Collection, CollectionAllocIn}};
/// use std::alloc::System;
///
/// let values = Array::<i32, VecBuffer<&System>>::try_from_iter_in([1, 2], &System).unwrap();
/// assert_eq!(values.owned(1), Some(2));
/// ```
pub struct VecBuffer<A = Global>(
    /// Selects the allocator type without holding one.
    PhantomData<fn() -> A>,
);
allocator_marker!(VecBuffer);
impl<A: Allocator> Buffer for VecBuffer<A> {
    type Alloc = A;
    type For<T: FixedSize> = Vec<T, A>;
}
impl<A: Allocator> EmptyBuffer for VecBuffer<A> {}

/// Owned boxed-slice storage.
///
/// Boxed slices use allocator `A` (global by default) and have no spare
/// capacity. They support allocator-aware construction of non-nullable
/// primitive, boolean and fixed-size list arrays whose children need no growth.
///
/// Allocator-aware construction may allocate a second time to remove spare
/// capacity. If exact capacity is unavailable, fallible constructors return
/// an allocation error and infallible constructors fall back to shrinking.
///
/// # Examples
///
/// ```
/// use narrow::buffer::{BoxBuffer, Buffer};
///
/// let values: <BoxBuffer as Buffer>::For<u16> = Box::from([1, 2]);
/// assert_eq!(&*values, &[1, 2]);
/// ```
pub struct BoxBuffer<A = Global>(
    /// Selects the allocator type without holding one.
    PhantomData<fn() -> A>,
);
allocator_marker!(BoxBuffer);
impl<A: Allocator> Buffer for BoxBuffer<A> {
    type Alloc = A;
    type For<T: FixedSize> = Box<[T], A>;
}
impl<A: Allocator> EmptyBuffer for BoxBuffer<A> {}

/// Reference-counted storage.
///
/// Allows immutable Arrow buffers to be shared within one thread without
/// copying their values.
///
/// # Examples
///
/// ```
/// use std::rc::Rc;
/// use narrow::buffer::{Buffer, RcBuffer};
///
/// let values: <RcBuffer as Buffer>::For<u16> = Rc::from([1, 2]);
/// assert_eq!(&*values, &[1, 2]);
/// ```
#[derive(Clone, Copy, Default, Debug)]
pub struct RcBuffer;
impl Buffer for RcBuffer {
    type Alloc = Global;
    type For<T: FixedSize> = Rc<[T]>;
}
impl EmptyBuffer for RcBuffer {}

/// Atomically reference-counted storage.
///
/// Allows immutable Arrow buffers to be shared across threads without copying
/// their values.
///
/// Like [`Arc`], this is only available on targets with atomic pointer
/// support (`target_has_atomic = "ptr"`).
///
/// # Examples
///
/// ```
/// use std::sync::Arc;
/// use narrow::buffer::{ArcBuffer, Buffer};
///
/// let values: <ArcBuffer as Buffer>::For<u16> = Arc::from([1, 2]);
/// assert_eq!(&*values, &[1, 2]);
/// ```
#[cfg(target_has_atomic = "ptr")]
#[derive(Clone, Copy, Default, Debug)]
pub struct ArcBuffer;
#[cfg(target_has_atomic = "ptr")]
impl Buffer for ArcBuffer {
    type Alloc = Global;
    type For<T: FixedSize> = Arc<[T]>;
}
#[cfg(target_has_atomic = "ptr")]
impl EmptyBuffer for ArcBuffer {}

/// Borrowed slice storage.
///
/// Lets a layout view caller-owned contiguous memory. The lifetime in the
/// storage type makes the borrowed ownership model visible to the compiler.
///
/// # Examples
///
/// ```
/// use narrow::buffer::{Buffer, SliceBuffer};
///
/// let source = [1_u16, 2];
/// let values: <SliceBuffer<'_> as Buffer>::For<u16> = &source;
/// assert_eq!(values, &[1, 2]);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct SliceBuffer<'slice>(PhantomData<&'slice ()>);
impl<'slice> Buffer for SliceBuffer<'slice> {
    type Alloc = Global;
    type For<T: FixedSize> = &'slice [T];
}
impl EmptyBuffer for SliceBuffer<'_> {}
