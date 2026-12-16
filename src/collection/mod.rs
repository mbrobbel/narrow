//! Collections of items.

pub mod owned;
pub mod view;

#[cfg(target_has_atomic = "ptr")]
pub mod arc;
pub mod array;
pub mod r#box;
pub mod rc;
pub mod slice;
pub mod vec;

pub mod flatten;

use core::{
    alloc::AllocError,
    fmt,
    iter::{self, FusedIterator, Map, RepeatN, Zip},
    ops::Range,
};

use crate::{collection::owned::IntoOwned, length::Length};

/// A collection of items.
///
/// Arrow values range from copyable scalars to borrowed slices of nested
/// data. `Collection` gives both forms one physical-sequence interface while
/// allowing each implementation to choose its cheapest view:
///
/// ```text
/// Collection
/// |-- View<'a>  borrowed access
/// `-- Owned     consuming access
/// ```
///
/// # Examples
///
/// ```
/// use narrow::collection::Collection;
///
/// let values = vec![1, 2, 3];
/// assert_eq!(values.view(1), Some(2));
/// assert_eq!(values.iter_views().sum::<i32>(), 6);
/// ```
pub trait Collection: Length {
    /// Borrowed view of an item in this collection
    type View<'collection>: Copy + IntoOwned<Self::Owned> + 'collection
    where
        Self: 'collection;

    /// Owned items in this collection
    type Owned;

    /// Returns a reference to an item at the given index in this collection or
    /// `None` if out of bounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::collection::Collection;
    ///
    /// assert_eq!([1, 2].view(1), Some(2));
    /// assert_eq!([1, 2].view(2), None);
    /// ```
    fn view(&self, index: usize) -> Option<Self::View<'_>>;

    /// Returns an owned item at the given index in this collection or `None`
    /// if out of bounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::collection::Collection;
    ///
    /// assert_eq!([1, 2].owned(0), Some(1));
    /// ```
    fn owned(&self, index: usize) -> Option<Self::Owned> {
        self.view(index).map(IntoOwned::into_owned)
    }

    /// Iterator that borrows a range of this collection and yields owned items.
    ///
    /// An [`OffsetView`](crate::offset::OffsetView) uses its child's range
    /// iterator as its [`Self::IntoIter`]. Collections without a specialized
    /// iterator can use [`IndexedOwnedRange`] and [`Self::indexed_owned_range`].
    type OwnedRange<'collection>: ExactSizeIterator<Item = Self::Owned>
        + DoubleEndedIterator
        + FusedIterator
        + Clone
    where
        Self: 'collection;

    /// Iterates over the owned items in `range` in order.
    ///
    /// Each item is equivalent to converting [`Self::view`] into an owned
    /// value. Contiguous collections can iterate over a single slice.
    /// Prefer converting items lazily so callers can consume just a prefix.
    ///
    /// # Panics
    ///
    /// Implementations must panic if `range.start > range.end`,
    /// `range.end > self.len()`, or an item being copied is missing.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::collection::Collection;
    ///
    /// let values = [1, 2, 3];
    /// assert_eq!(values.iter_owned_range(1..3).collect::<Vec<_>>(), [2, 3]);
    /// ```
    fn iter_owned_range(&self, range: Range<usize>) -> Self::OwnedRange<'_>;

    /// Iterates over a range by converting each [`Self::view`] into an owned item.
    ///
    /// Implementations that use [`IndexedOwnedRange`] as their [`Self::OwnedRange`]
    /// can delegate [`Self::iter_owned_range`] to this method.
    ///
    /// # Panics
    ///
    /// Panics if the range is reversed or out of bounds, or an item is missing
    /// when the iterator reads it.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::collection::Collection;
    ///
    /// let items = [1, 2, 3];
    /// assert_eq!(items.indexed_owned_range(1..3).rev().collect::<Vec<_>>(), [3, 2]);
    /// ```
    #[inline]
    fn indexed_owned_range(&self, range: Range<usize>) -> IndexedOwnedRange<'_, Self> {
        assert!(
            range.start <= range.end && range.end <= self.len(),
            "invalid range"
        );
        let len = range.len();
        range
            .zip(iter::repeat_n(self, len))
            .map(|(index, collection)| collection.view(index).expect("index in range").into_owned())
    }

    /// Iterator over referenced items in this collection.
    type Iter<'collection>: Iterator<Item = Self::View<'collection>>
    where
        Self: 'collection;

    /// Returns an iterator over references to the items in this collection.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::collection::Collection;
    ///
    /// assert_eq!([1, 2].iter_views().sum::<i32>(), 3);
    /// ```
    fn iter_views(&self) -> Self::Iter<'_>;

    /// Iterator over owned items in this collection.
    type IntoIter: ExactSizeIterator<Item = Self::Owned>;

    /// Consumes the collection and yields owned items.
    ///
    /// A collection such as a `Vec` can move out its items. A borrowed
    /// collection such as an offset row materializes owned values from views.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::collection::Collection;
    ///
    /// let values: Vec<_> = [1, 2].into_iter_owned().collect();
    /// assert_eq!(values, [1, 2]);
    /// ```
    fn into_iter_owned(self) -> Self::IntoIter;
}

/// An owned range that looks up each item with [`Collection::view`].
pub type IndexedOwnedRange<'a, C> =
    Map<Zip<Range<usize>, RepeatN<&'a C>>, fn((usize, &'a C)) -> <C as Collection>::Owned>;

/// Immutable access to a physical child collection.
///
/// A physical child does not necessarily correspond to an Arrow schema child.
/// For example, variable-size binary data exposes a physical child even though
/// Arrow represents it as a data buffer.
///
/// Nested layouts are wrappers around other physical collections. A shared
/// child-access trait lets exporters and introspection code recurse through
/// those wrappers without matching every concrete layout, while the name
/// deliberately distinguishes physical children from schema children.
///
/// # Examples
///
/// ```
/// use narrow::{collection::ChildRef, offset::Offsets};
///
/// let values = [vec![1, 2]].into_iter().collect::<Offsets<Vec<i32>>>();
/// assert_eq!(values.child_ref(), &[1, 2]);
/// ```
pub trait ChildRef {
    /// Physical child collection.
    type Child: Collection;

    /// Returns the physical child collection.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::{collection::ChildRef, offset::Offsets};
    ///
    /// let values = [vec![1, 2]].into_iter().collect::<Offsets<Vec<i32>>>();
    /// assert_eq!(values.child_ref(), &[1, 2]);
    /// ```
    fn child_ref(&self) -> &Self::Child;
}

/// Error returned when a collection cannot reserve capacity.
///
/// Like `alloc`'s [`TryReserveError`][std], it tells apart a request the
/// collection cannot represent from an allocator that failed to provide the
/// memory.
///
/// [std]: https://doc.rust-lang.org/alloc/collections/struct.TryReserveError.html
///
/// # Examples
///
/// ```
/// use narrow::collection::{CollectionAllocIn, TryReserveError};
/// use std::alloc::Global;
///
/// let result = <Vec<u8> as CollectionAllocIn>::try_with_capacity_in(usize::MAX, Global);
/// assert_eq!(result, Err(TryReserveError::CapacityOverflow));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TryReserveError {
    /// The requested capacity exceeds what the collection can address, such
    /// as more than `isize::MAX` bytes or more items than its offsets can
    /// represent.
    CapacityOverflow,
    /// The allocator failed to provide the memory.
    AllocError(AllocError),
}

impl From<AllocError> for TryReserveError {
    fn from(error: AllocError) -> Self {
        Self::AllocError(error)
    }
}

impl fmt::Display for TryReserveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::CapacityOverflow => {
                f.write_str("capacity exceeds what the collection can address")
            }
            Self::AllocError(_) => f.write_str("memory allocation failed"),
        }
    }
}

impl core::error::Error for TryReserveError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match *self {
            Self::CapacityOverflow => None,
            Self::AllocError(ref error) => Some(error),
        }
    }
}

/// An allocatable collection of items using a caller-provided allocator.
///
/// Allocation is a separate capability from [`Collection`], so borrowed and
/// fixed-capacity storage can still represent Arrow data. Making the allocator
/// explicit also lets nested layouts route child allocations through the same
/// storage policy.
///
/// Inherent methods such as `Vec::with_capacity_in` take precedence over
/// trait methods. Use fully qualified syntax to call this trait explicitly.
///
/// # Examples
///
/// ```
/// use narrow::collection::CollectionAllocIn;
/// use std::alloc::Global;
///
/// let values = <Vec<u8> as CollectionAllocIn>::from_iter_in([1, 2], Global);
/// assert_eq!(values, [1, 2]);
/// ```
pub trait CollectionAllocIn: Collection + Sized {
    /// Allocator used to construct this collection.
    type Alloc: Clone;

    /// Constructs a new, empty collection with at least the specified capacity
    /// using `alloc`.
    ///
    /// Unlike [`CollectionAllocIn::try_with_capacity_in`], this method does not
    /// return reservation failures. Implementations use their allocator's
    /// native infallible failure handling.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::collection::CollectionAllocIn;
    /// use std::alloc::Global;
    ///
    /// let values = <Vec<u8> as CollectionAllocIn>::with_capacity_in(4, Global);
    /// assert!(values.capacity() >= 4);
    /// ```
    #[must_use]
    fn with_capacity_in(capacity: usize, alloc: Self::Alloc) -> Self;

    /// Constructs a collection from `iter` using `alloc`.
    ///
    /// Unlike [`CollectionAllocIn::try_from_iter_in`], this method does not
    /// return reservation failures. Implementations use their allocator's
    /// native infallible failure handling.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::collection::CollectionAllocIn;
    /// use std::alloc::Global;
    ///
    /// assert_eq!(<Vec<u8> as CollectionAllocIn>::from_iter_in([1, 2], Global), [1, 2]);
    /// ```
    #[must_use]
    fn from_iter_in<I: IntoIterator<Item = Self::Owned>>(iter: I, alloc: Self::Alloc) -> Self;

    /// Tries to construct an empty collection with the requested capacity.
    ///
    /// # Errors
    ///
    /// Returns [`TryReserveError::CapacityOverflow`] when `capacity` exceeds
    /// what the collection can address, or [`TryReserveError::AllocError`]
    /// when the allocator fails.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::collection::CollectionAllocIn;
    /// use std::alloc::Global;
    ///
    /// assert!(<Vec<u8> as CollectionAllocIn>::try_with_capacity_in(4, Global).is_ok());
    /// ```
    fn try_with_capacity_in(capacity: usize, alloc: Self::Alloc) -> Result<Self, TryReserveError>;

    /// Tries to construct a collection from `iter`.
    ///
    /// # Errors
    ///
    /// Returns [`TryReserveError::CapacityOverflow`] when the items exceed what
    /// the collection can address, or [`TryReserveError::AllocError`] when the
    /// allocator fails.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::collection::CollectionAllocIn;
    /// use std::alloc::Global;
    ///
    /// let values = <Vec<u8> as CollectionAllocIn>::try_from_iter_in([1, 2], Global).unwrap();
    /// assert_eq!(values, [1, 2]);
    /// ```
    fn try_from_iter_in<I: IntoIterator<Item = Self::Owned>>(
        iter: I,
        alloc: Self::Alloc,
    ) -> Result<Self, TryReserveError>;
}

/// An allocatable collection of items using its default allocator.
///
/// This trait is implemented automatically for every [`CollectionAllocIn`]
/// whose allocator implements [`Default`] and which can be constructed through
/// [`Default`] and [`FromIterator`].
///
/// This convenience layer removes the allocator argument only when a storage
/// backend has a natural default. Generic layout code can use
/// [`CollectionAllocIn`] when that assumption does not hold.
///
/// # Examples
///
/// ```
/// use narrow::collection::CollectionAlloc;
///
/// let values = <Vec<u8> as CollectionAlloc>::with_capacity(4);
/// assert!(values.capacity() >= 4);
/// ```
pub trait CollectionAlloc:
    CollectionAllocIn<Alloc: Default> + Default + FromIterator<Self::Owned>
{
    /// Constructs a new, empty collection with at least the specified capacity.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::collection::CollectionAlloc;
    ///
    /// let values = <Vec<u8> as CollectionAlloc>::with_capacity(4);
    /// assert!(values.capacity() >= 4);
    /// ```
    #[must_use]
    fn with_capacity(capacity: usize) -> Self {
        <Self as CollectionAllocIn>::with_capacity_in(capacity, Default::default())
    }
}

impl<C> CollectionAlloc for C
where
    C: CollectionAllocIn + Default + FromIterator<C::Owned>,
    C::Alloc: Default,
{
}

/// A re-allocatable collection of items.
///
/// Growth is modeled separately from initial allocation because not every
/// Arrow buffer can grow. Builders can require this trait without excluding
/// borrowed or fixed-capacity collections from read-only APIs.
///
/// Use `CollectionRealloc::allocator(&values)` to obtain an owned handle.
/// The inherent `Vec::allocator` method returns a reference.
///
/// # Examples
///
/// ```
/// use narrow::collection::CollectionRealloc;
///
/// let mut values = vec![1];
/// CollectionRealloc::reserve(&mut values, 1);
/// values.extend([2]);
/// assert_eq!(values, [1, 2]);
/// ```
pub trait CollectionRealloc: CollectionAllocIn + Extend<Self::Owned> {
    /// Returns the allocator used by this collection.
    ///
    /// Composite collections use the cloned handle when they need to create a
    /// child buffer after construction.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::collection::{CollectionAllocIn, CollectionRealloc};
    /// use std::alloc::Global;
    ///
    /// let values = vec![1_u8];
    /// let alloc: Global = CollectionRealloc::allocator(&values);
    /// let sibling = <Vec<u16> as CollectionAllocIn>::with_capacity_in(2, alloc);
    /// assert!(sibling.capacity() >= 2);
    /// ```
    fn allocator(&self) -> Self::Alloc;

    /// Tries to reserve capacity for at least `additional` more items.
    ///
    /// # Errors
    ///
    /// Returns [`TryReserveError::CapacityOverflow`] when the new capacity
    /// exceeds what the collection can address, or
    /// [`TryReserveError::AllocError`] when the allocator fails.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::collection::CollectionRealloc;
    ///
    /// let mut values = Vec::<u8>::new();
    /// assert!(CollectionRealloc::try_reserve(&mut values, 4).is_ok());
    /// ```
    fn try_reserve(&mut self, additional: usize) -> Result<(), TryReserveError>;

    /// Tries to extend this collection with the contents of `iter`.
    ///
    /// # Errors
    ///
    /// Returns [`TryReserveError::CapacityOverflow`] when the extended
    /// collection would exceed what it can address, or
    /// [`TryReserveError::AllocError`] when the allocator fails. The
    /// collection's logical contents are unchanged when this fails.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::collection::CollectionRealloc;
    ///
    /// let mut values = vec![1];
    /// CollectionRealloc::try_extend(&mut values, [2]).unwrap();
    /// assert_eq!(values, [1, 2]);
    /// ```
    fn try_extend<I: IntoIterator<Item = Self::Owned>>(
        &mut self,
        iter: I,
    ) -> Result<(), TryReserveError>;

    /// Reserves capacity for at least `additional` more items to be inserted in this collection.
    ///
    /// Unlike [`CollectionRealloc::try_reserve`], this method does not return
    /// reservation failures. Implementations use their allocator's native
    /// infallible failure handling.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::collection::CollectionRealloc;
    ///
    /// let mut values = Vec::<u8>::new();
    /// CollectionRealloc::reserve(&mut values, 4);
    /// assert!(values.capacity() >= 4);
    /// ```
    fn reserve(&mut self, additional: usize);

    /// Shortens this collection to `len` items, dropping the rest.
    ///
    /// If `len` is greater than or equal to the current length, this has no
    /// effect.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::collection::CollectionRealloc;
    ///
    /// let mut values = vec![1, 2, 3];
    /// CollectionRealloc::truncate(&mut values, 2);
    /// assert_eq!(values, [1, 2]);
    /// CollectionRealloc::truncate(&mut values, 4);
    /// assert_eq!(values, [1, 2]);
    /// ```
    fn truncate(&mut self, len: usize);
}

#[cfg(test)]
pub(crate) mod tests {
    extern crate alloc;

    use alloc::vec::Vec;
    use core::fmt::Debug;

    use crate::collection::view::AsView;

    use super::*;

    fn assert_collection_alloc<C: CollectionAlloc>() {}

    #[test]
    fn try_reserve_error_source() {
        use alloc::string::ToString;
        use core::error::Error;

        let overflow = TryReserveError::CapacityOverflow;
        assert!(overflow.source().is_none());
        assert_eq!(
            overflow.to_string(),
            "capacity exceeds what the collection can address"
        );

        let failed = TryReserveError::from(AllocError);
        assert_eq!(failed, TryReserveError::AllocError(AllocError));
        assert!(failed.source().is_some_and(<dyn Error>::is::<AllocError>));
        assert_eq!(failed.to_string(), "memory allocation failed");
    }

    #[test]
    fn collection_alloc_is_blanket_implemented() {
        assert_collection_alloc::<Vec<u32>>();
    }

    #[test]
    fn iter_owned_range() {
        extern crate std;
        use crate::array::Array;
        use alloc::{boxed::Box, rc::Rc, vec};
        use std::panic::{RefUnwindSafe, catch_unwind};

        fn check<C: Collection<Owned = Vec<u32>> + RefUnwindSafe>(items: &C, rows: &[Vec<u32>]) {
            for start in 0..=rows.len() {
                for end in start..=rows.len() {
                    let copied: Box<[_]> = items.iter_owned_range(start..end).collect();
                    assert_eq!(&*copied, &rows[start..end]);
                }
            }
            for range in [
                Range { start: 2, end: 1 },
                0..usize::MAX,
                usize::MAX..usize::MAX,
            ] {
                assert!(
                    catch_unwind(|| items.iter_owned_range(range).collect::<Vec<_>>()).is_err()
                );
            }
        }

        let rows = [vec![], vec![1, 2], vec![3]];
        check(&rows, &rows);
        check(&rows.as_slice(), &rows);
        check(&rows.to_vec(), &rows);
        check(&Box::<[_]>::from(rows.clone()), &rows);
        check(&Rc::<[_]>::from(rows.clone()), &rows);
        #[cfg(target_has_atomic = "ptr")]
        check(&alloc::sync::Arc::<[_]>::from(rows.clone()), &rows);
        check(&rows.iter().cloned().collect::<Array<Vec<u32>>>(), &rows);
    }

    pub(crate) fn round_trip<
        C: for<'any> CollectionAlloc<Owned = T, View<'any>: Debug>,
        T: for<'this> AsView<'this, View: Debug> + Clone + Default + Debug + PartialEq,
    >(
        items: impl IntoIterator<Item = T>,
    ) {
        let input = items.into_iter().collect::<Vec<_>>();
        let collection = input.clone().into_iter().collect::<C>();
        let len = collection.len();
        assert_eq!(input.len(), len);
        collection
            .iter_views()
            .enumerate()
            .for_each(|(index, item)| {
                // TODO: compare views
                assert_eq!(input[index], item.into_owned());
            });
        let collection_into_iter = collection.into_iter_owned();
        assert_eq!(collection_into_iter.size_hint(), (len, Some(len)));
        assert_eq!(collection_into_iter.len(), len);
        assert_eq!(input, collection_into_iter.collect::<Vec<_>>());
    }
}
