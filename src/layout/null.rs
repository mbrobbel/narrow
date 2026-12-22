//! The Arrow null layout: a length with no data or validity buffers.

extern crate alloc;

use alloc::alloc::Global;
use core::{
    fmt,
    iter::{RepeatN, repeat_n},
    marker::PhantomData,
    ops::Range,
};

use crate::{
    buffer::Buffer,
    collection::{
        Collection, CollectionAllocIn, CollectionRealloc, IndexedOwnedRange, TryReserveError,
        owned::IntoOwned, view::AsView,
    },
    layout::{Layout, MemoryLayout},
    length::Length,
    nullability::NonNullable,
};

/// A single-value type that can be reconstructed without storing any data.
///
/// Implementations must represent one value, reproduced by `Default`. This
/// includes `()` and fieldless structs. To store such a type in an array of
/// nulls, implement [`Layout<NonNullable>`](Layout) and select
/// `Nulls<Self, Storage::Alloc>`. `IntoOwned<Self>` lets collection
/// views return the unit value directly. Nesting a custom unit in a
/// variable-size list also requires an [`AsView`] implementation.
///
/// This is a semantic contract, not a memory-safety requirement: no unsafe
/// code relies on it. Implementing it for a type with multiple values loses
/// information: inputs are discarded and reads reconstruct `T::default()`.
/// A type such as `struct Flag(bool)` must therefore not implement `Unit`.
///
/// ```
/// use narrow::{
///     array::Array, buffer::Buffer, collection::{Collection, owned::IntoOwned},
///     layout::{Layout, null::{Nulls, Unit}}, nullability::NonNullable,
/// };
///
/// #[derive(Clone, Copy, Default, Debug, PartialEq)]
/// struct Marker;
/// impl IntoOwned<Self> for Marker {
///     fn into_owned(self) -> Self { self }
/// }
/// impl Unit for Marker {}
/// impl Layout<NonNullable> for Marker {
///     type Memory<Storage: Buffer> = Nulls<Self, Storage::Alloc>;
/// }
/// let values = [Marker; 2].into_iter().collect::<Array<Marker>>();
/// assert_eq!(values.owned(1), Some(Marker));
/// ```
pub trait Unit: Copy + Default + IntoOwned<Self> + 'static {}

impl Unit for () {}

impl Layout<NonNullable> for () {
    type Memory<Storage: Buffer> = Nulls<(), Storage::Alloc>;
}

impl IntoOwned<()> for () {
    fn into_owned(self) {}
}

impl<'a> AsView<'a> for () {
    type View = Self;
    fn as_view(&'a self) {}

    type SliceOwned = core::iter::Copied<core::slice::Iter<'a, Self>>;

    fn slice_owned(slice: &'a [Self]) -> Self::SliceOwned {
        slice.iter().copied()
    }
}

/// A sequence containing only nulls, without allocated buffers.
///
/// Every slot is null, so the Arrow null count equals the length. Unlike
/// other layouts, this has no backing buffer and does not implement
/// `BufferRef`. It retains the allocator handle so a parent layout can
/// allocate related buffers, such as list offsets. The default [`Global`]
/// handle occupies no space.
///
/// ```
/// use narrow::{array::Array, collection::Collection, layout::null::Nulls, length::Length};
/// let values = [(); 3].into_iter().collect::<Array<()>>();
/// assert_eq!(values.len(), 3);
/// assert_eq!(values.owned(0), Some(()));
/// assert_eq!(values.owned(3), None);
/// let values = Array::<()>::from_buffer(Nulls::new(10));
/// assert_eq!(values.len(), 10);
/// ```
///
/// `Option<()>` is unsupported because this layout cannot preserve the
/// distinction between `Some(())` and `None`.
///
/// ```compile_fail
/// use narrow::array::Array;
/// let _: Array<Option<()>>;
/// ```
#[derive(Clone, Copy, Default)]
pub struct Nulls<T: Unit = (), A = Global> {
    len: usize,
    alloc: A,
    item: PhantomData<T>,
}

impl<T: Unit> Nulls<T> {
    /// Constructs a sequence of `len` nulls without allocating memory.
    #[must_use]
    pub const fn new(len: usize) -> Self {
        Self::new_in(len, Global)
    }
}

impl<T: Unit, A> Nulls<T, A> {
    /// Constructs `len` nulls and retains `alloc` for sibling buffers.
    /// This takes constant time and allocates no memory.
    #[must_use]
    pub const fn new_in(len: usize, alloc: A) -> Self {
        Self {
            len,
            alloc,
            item: PhantomData,
        }
    }

    /// Counts the new nulls before updating the length so overflow leaves it unchanged.
    fn try_extend_len(&mut self, iter: impl IntoIterator<Item = T>) -> Result<(), TryReserveError> {
        self.len = iter
            .into_iter()
            .try_fold(self.len, |len, _| len.checked_add(1))
            .ok_or(TryReserveError::CapacityOverflow)?;
        Ok(())
    }
}

impl<T: Unit, A> fmt::Debug for Nulls<T, A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Nulls")
            .field("len", &self.len)
            .finish_non_exhaustive()
    }
}

impl<T: Unit, A> PartialEq for Nulls<T, A> {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len
    }
}
impl<T: Unit, A> Eq for Nulls<T, A> {}

impl<T: Unit, A> Length for Nulls<T, A> {
    fn len(&self) -> usize {
        self.len
    }
}
impl<T: Unit, A> MemoryLayout for Nulls<T, A> {}
impl<T: Unit, A> Collection for Nulls<T, A> {
    type Owned = T;
    type View<'a>
        = T
    where
        Self: 'a;
    type OwnedRange<'a>
        = IndexedOwnedRange<'a, Self>
    where
        Self: 'a;
    type Iter<'a>
        = RepeatN<T>
    where
        Self: 'a;
    type IntoIter = RepeatN<T>;
    fn view(&self, index: usize) -> Option<T> {
        (index < self.len).then(T::default)
    }
    #[inline]
    fn iter_owned_range(&self, range: Range<usize>) -> Self::OwnedRange<'_> {
        self.indexed_owned_range(range)
    }
    fn iter_views(&self) -> Self::Iter<'_> {
        repeat_n(T::default(), self.len)
    }
    fn into_iter_owned(self) -> Self::IntoIter {
        repeat_n(T::default(), self.len)
    }
}
impl<T: Unit, A> Extend<T> for Nulls<T, A> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        self.try_extend_len(iter)
            .expect("null length exceeds usize");
    }
}
impl<T: Unit, A: Default> FromIterator<T> for Nulls<T, A> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut values = Self::default();
        values.extend(iter);
        values
    }
}
impl<T: Unit, A: Clone> CollectionAllocIn for Nulls<T, A> {
    type Alloc = A;
    fn with_capacity_in(_: usize, alloc: A) -> Self {
        Self::new_in(0, alloc)
    }
    fn try_with_capacity_in(capacity: usize, alloc: A) -> Result<Self, TryReserveError> {
        Ok(Self::with_capacity_in(capacity, alloc))
    }
    fn from_iter_in<I: IntoIterator<Item = T>>(iter: I, alloc: A) -> Self {
        let mut values = Self::with_capacity_in(0, alloc);
        values.extend(iter);
        values
    }
    fn try_from_iter_in<I: IntoIterator<Item = T>>(
        iter: I,
        alloc: A,
    ) -> Result<Self, TryReserveError> {
        let mut values = Self::with_capacity_in(0, alloc);
        values.try_extend(iter)?;
        Ok(values)
    }
}
impl<T: Unit, A: Clone> CollectionRealloc for Nulls<T, A> {
    fn allocator(&self) -> A {
        self.alloc.clone()
    }
    fn try_reserve(&mut self, additional: usize) -> Result<(), TryReserveError> {
        self.len
            .checked_add(additional)
            .map(|_| ())
            .ok_or(TryReserveError::CapacityOverflow)
    }
    fn reserve(&mut self, additional: usize) {
        self.try_reserve(additional)
            .expect("null length exceeds usize");
    }
    fn try_extend<I: IntoIterator<Item = T>>(&mut self, iter: I) -> Result<(), TryReserveError> {
        self.try_extend_len(iter)
    }
    fn truncate(&mut self, len: usize) {
        self.len = self.len.min(len);
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use super::*;
    use crate::{array::Array, collection::tests::round_trip};
    use alloc::{vec, vec::Vec};
    #[test]
    fn collection() {
        round_trip::<Nulls, _>([(); 3]);
        round_trip::<Array<()>, _>([(); 3]);
        round_trip::<Array<()>, _>([]);
        round_trip::<Array<[(); 2]>, _>([[(); 2]; 3]);
        round_trip::<Array<Option<[(); 2]>>, _>([Some([(); 2]), None]);
        round_trip::<Array<Vec<()>>, _>([vec![], vec![(); 3], vec![()]]);
        round_trip::<Array<Option<Vec<()>>>, _>([Some(vec![()]), None]);
    }

    #[test]
    fn counting_nulls_does_not_require_a_cloneable_handle() {
        fn append<Storage: Buffer>(values: &mut Array<(), Storage>) {
            values.extend([()]);
        }

        #[derive(Default)]
        struct Handle;

        let mut values = Array::<()>::default();
        append(&mut values);
        assert_eq!(values.len(), 1);
        let nulls = [(); 2].into_iter().collect::<Nulls<(), Handle>>();
        assert_eq!(nulls.len(), 2);
    }

    #[test]
    fn owned_range_converts_units_lazily() {
        use core::sync::atomic::{AtomicUsize, Ordering};

        static DEFAULTS: AtomicUsize = AtomicUsize::new(0);
        static CONVERSIONS: AtomicUsize = AtomicUsize::new(0);

        #[derive(Clone, Copy, Debug, PartialEq)]
        struct Marker;

        impl Default for Marker {
            fn default() -> Self {
                DEFAULTS.fetch_add(1, Ordering::Relaxed);
                Self
            }
        }

        impl IntoOwned<Self> for Marker {
            fn into_owned(self) -> Self {
                CONVERSIONS.fetch_add(1, Ordering::Relaxed);
                self
            }
        }

        impl Unit for Marker {}

        let nulls = Nulls::<Marker>::new(3);
        assert_eq!(nulls.iter_owned_range(3..3).next(), None);
        let mut values = nulls.iter_owned_range(1..3);
        assert_eq!(DEFAULTS.load(Ordering::Relaxed), 0);
        assert_eq!(values.next_back(), Some(Marker));
        assert_eq!(CONVERSIONS.load(Ordering::Relaxed), 1);
        assert_eq!(values.next(), Some(Marker));
        assert_eq!(DEFAULTS.load(Ordering::Relaxed), 2);
        assert_eq!(CONVERSIONS.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn custom_unit() {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        struct Marker;
        impl IntoOwned<Self> for Marker {
            fn into_owned(self) -> Self {
                self
            }
        }
        impl Unit for Marker {}
        impl<'a> AsView<'a> for Marker {
            type View = Self;
            fn as_view(&'a self) -> Self {
                *self
            }

            type SliceOwned = core::iter::Copied<core::slice::Iter<'a, Self>>;

            fn slice_owned(slice: &'a [Self]) -> Self::SliceOwned {
                slice.iter().copied()
            }
        }
        impl Layout<NonNullable> for Marker {
            type Memory<Storage: Buffer> = Nulls<Self, Storage::Alloc>;
        }

        round_trip::<Array<Marker>, _>([Marker; 4]);
        round_trip::<Array<Vec<Marker>>, _>([vec![], vec![Marker; 2]]);
        assert_eq!(
            core::mem::size_of::<Nulls<Marker>>(),
            core::mem::size_of::<usize>()
        );
        let mut values =
            Nulls::<Marker>::try_with_capacity_in(usize::MAX, Global).expect("no allocation");
        assert!(values.is_empty());
        values.try_extend([Marker; 2]).expect("length fits");
        assert_eq!(values.owned(1), Some(Marker));
        assert_eq!(values.owned(2), None);
        let built = Nulls::<Marker>::try_from_iter_in([Marker; 2], Global).expect("length fits");
        assert_eq!(values, built);
    }

    #[test]
    fn bounds_and_growth() {
        let mut values = Nulls::<()>::new(usize::MAX);
        assert_eq!(values.view(usize::MAX), None);
        assert_eq!(values.view(usize::MAX - 1), Some(()));
        assert_eq!(
            values.try_reserve(1),
            Err(TryReserveError::CapacityOverflow)
        );
        assert_eq!(
            values.try_extend([()]),
            Err(TryReserveError::CapacityOverflow)
        );
        assert_eq!(values.len(), usize::MAX);
        let mut almost_full = Nulls::<()>::new(usize::MAX - 1);
        assert_eq!(
            almost_full.try_extend([(); 2]),
            Err(TryReserveError::CapacityOverflow)
        );
        assert_eq!(almost_full.len(), usize::MAX - 1);
        values.truncate(2);
        values.extend([()]);
        values.truncate(10);
        assert_eq!(values.len(), 3);
        let mut iter = values.into_iter_owned();
        assert_eq!(iter.len(), 3);
        assert_eq!(iter.next_back(), Some(()));
        assert_eq!(iter.len(), 2);
    }
}
