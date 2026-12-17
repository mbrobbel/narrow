//! Offset-based collections for storing variable-length items compactly.

extern crate alloc;

use alloc::vec::Vec;

use core::{
    borrow::Borrow,
    fmt::{self, Debug},
    iter::{self, FusedIterator, Zip},
    marker::PhantomData,
    mem,
    num::TryFromIntError,
    ops::Range,
    slice,
};

use crate::{
    buffer::{Buffer, BufferRef, VecBuffer},
    collection::{
        ChildRef, Collection, CollectionAlloc, CollectionAllocIn, CollectionRealloc,
        IndexedOwnedRange, TryReserveError, owned::IntoOwned,
    },
    fixed_size::FixedSize,
    length::Length,
};

/// An integer type used to index the values in an [`Offsets`] collection.
///
/// The supported offset types are [`i32`] and [`i64`].
///
/// These two types match Arrow's standard and large variable-size layouts.
/// Restricting the trait to them keeps the Rust type sufficient to determine
/// the corresponding Arrow format.
///
/// # Examples
///
/// ```
/// use narrow::offset::Offset;
///
/// fn to_index<T: Offset>(offset: T) -> usize {
///     offset.as_usize()
/// }
/// assert_eq!(to_index(3_i32), 3);
/// ```
pub trait Offset:
    Default
    + FixedSize
    + Ord
    + Into<i64>
    + TryFrom<usize, Error = TryFromIntError>
    + TryInto<usize, Error = TryFromIntError>
    + sealed::Sealed
{
    /// Adds two offsets, panicking if the result overflows.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::offset::Offset;
    ///
    /// assert_eq!(Offset::strict_add(1_i32, 2), 3);
    /// ```
    #[must_use]
    fn strict_add(self, other: Self) -> Self;

    /// Converts this offset to a [`usize`], panicking if it does not fit.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::offset::Offset;
    ///
    /// assert_eq!(3_i64.as_usize(), 3);
    /// ```
    fn as_usize(self) -> usize {
        self.try_into().unwrap_or_else(|e| panic!("{e}"))
    }
}

mod sealed {
    pub trait Sealed {}
    impl Sealed for i32 {}
    impl Sealed for i64 {}
}

impl Offset for i32 {
    fn strict_add(self, other: Self) -> Self {
        self.strict_add(other)
    }
}
impl Offset for i64 {
    fn strict_add(self, other: Self) -> Self {
        self.strict_add(other)
    }
}

/// A variable-length collection backed by a flat data collection and offsets.
///
/// The offset buffer contains one more entry than the number of items: each
/// adjacent pair describes the start and end of one item.
///
/// <https://arrow.apache.org/docs/format/Columnar.html#variable-size-binary-layout>
///
/// Lists and binary values share Arrow's flat representation. The child stores
/// all elements contiguously, while adjacent offsets recover each logical item:
///
/// ```text
/// offsets: [0, 2, 2, 5]
/// data:    [a, b, c, d, e]
/// items:   [a, b]  []  [c, d, e]
/// ```
///
/// `U` controls the owned item reconstructed from a range; it does not change
/// these physical buffers.
///
/// # Guarantees
///
/// When `Storage` is one of narrow's storages ([`VecBuffer`],
/// [`BoxBuffer`](crate::buffer::BoxBuffer), [`RcBuffer`](crate::buffer::RcBuffer),
/// [`ArcBuffer`](crate::buffer::ArcBuffer),
/// [`ArrayBuffer`](crate::buffer::ArrayBuffer) or
/// [`SliceBuffer`](crate::buffer::SliceBuffer)), the offsets buffer holds at
/// least one offset, starts at zero, and each offset is at least the one before
/// it. This holds after every safe operation, including one that panics or
/// returns an error, whatever length the data `T` reports. Unsafe code may rely
/// on it, and weakening it is a breaking change. That the last offset is within
/// the data depends on `T` reporting its length correctly.
///
/// # Examples
///
/// ```
/// use narrow::{collection::Collection, offset::Offsets};
///
/// let values = [vec![1, 2], vec![3]].into_iter().collect::<Offsets<Vec<i32>>>();
/// assert_eq!(values.owned(0), Some(vec![1, 2]));
/// ```
pub struct Offsets<
    T: Collection,
    OffsetItem: Offset = i32,
    Storage: Buffer = VecBuffer,
    U = Vec<<T as Collection>::Owned>,
> {
    data: T,
    #[allow(clippy::struct_field_names)]
    offsets: Storage::For<OffsetItem>,
    _collection: PhantomData<U>,
}

/// Error returned by [`Offsets::try_from_parts`].
///
/// Arrow relies on an initial zero and monotonically increasing, in-bounds
/// offsets. Validating those rules once makes every adjacent pair a safe range
/// into the flat child collection.
///
/// # Examples
///
/// ```
/// use narrow::offset::{Offsets, OffsetsError};
///
/// let error = Offsets::<Vec<i32>>::try_from_parts(vec![], vec![]).unwrap_err();
/// assert_eq!(error, OffsetsError::Empty);
/// let error = Offsets::<Vec<i32>>::try_from_parts(vec![], vec![1]).unwrap_err();
/// assert_eq!(error, OffsetsError::NonZeroFirst { first: 1 });
/// let error = Offsets::<Vec<i32>>::try_from_parts(vec![], vec![0, -1]).unwrap_err();
/// assert_eq!(error, OffsetsError::Negative { index: 1 });
/// let error = Offsets::<Vec<i32>>::try_from_parts(vec![0], vec![0, 1, 0]).unwrap_err();
/// assert_eq!(error, OffsetsError::NonMonotonic { index: 2 });
/// let error = Offsets::<Vec<i32>>::try_from_parts(vec![], vec![0, 1]).unwrap_err();
/// assert_eq!(error, OffsetsError::OutOfBounds { last: 1, data: 0 });
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OffsetsError {
    /// The offsets buffer is empty; it must contain at least one offset.
    Empty,
    /// The first offset is not zero (required by the Arrow `n + 1`
    /// representation).
    NonZeroFirst {
        /// The value of the first offset.
        first: i64,
    },
    /// The offset at `index` is negative.
    Negative {
        /// The index of the negative offset.
        index: usize,
    },
    /// The offset at `index` is smaller than the preceding offset.
    NonMonotonic {
        /// The index of the offset that breaks monotonicity.
        index: usize,
    },
    /// The last offset exceeds the length of the data.
    OutOfBounds {
        /// The value of the last offset.
        last: i64,
        /// The length of the data.
        data: usize,
    },
}

impl fmt::Display for OffsetsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Empty => write!(f, "offsets buffer must contain at least one offset"),
            Self::NonZeroFirst { first } => write!(f, "first offset ({first}) is not zero"),
            Self::Negative { index } => write!(f, "offset at index {index} is negative"),
            Self::NonMonotonic { index } => {
                write!(f, "offset at index {index} is not monotonically increasing")
            }
            Self::OutOfBounds { last, data } => write!(
                f,
                "last offset ({last}) exceeds the length of the data ({data})"
            ),
        }
    }
}

impl core::error::Error for OffsetsError {}

impl<T: Collection, OffsetItem: Offset, Storage: Buffer, U> Offsets<T, OffsetItem, Storage, U> {
    /// Returns the view of the item between the `start` and `end` offsets.
    fn view_between(
        &self,
        start: OffsetItem,
        end: OffsetItem,
    ) -> OffsetView<'_, T, OffsetItem, Storage, U> {
        OffsetView {
            collection: self,
            start: start.as_usize(),
            end: end.as_usize(),
        }
    }

    /// Constructs [`Offsets`] from a `data` collection and its `offsets`
    /// buffer.
    ///
    /// # Errors
    ///
    /// Returns an [`OffsetsError`] when the offsets buffer is empty, its first
    /// offset is not zero, it contains a negative offset, it is not
    /// monotonically increasing, or when its last offset exceeds the length of
    /// the data.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::{collection::Collection, offset::Offsets};
    ///
    /// let values = Offsets::<Vec<i32>>::try_from_parts(vec![1, 2, 3], vec![0, 2, 3]).unwrap();
    /// assert_eq!(values.owned(0), Some(vec![1, 2]));
    /// ```
    #[inline]
    pub fn try_from_parts(
        data: T,
        offsets: Storage::For<OffsetItem>,
    ) -> Result<Self, OffsetsError> {
        Self::validate(&data, &offsets)?;
        Ok(Self {
            data,
            offsets,
            _collection: PhantomData,
        })
    }

    /// Constructs [`Offsets`] from a `data` collection and its `offsets`
    /// buffer, panicking instead of returning an [`OffsetsError`].
    ///
    /// This is [`Offsets::try_from_parts`] without the `Result`, for callers
    /// that know their parts are valid.
    ///
    /// # Panics
    ///
    /// Panics when the offsets buffer is empty, its first offset is not zero,
    /// it contains a negative offset, it is not monotonically increasing, or
    /// when its last offset exceeds the length of the data.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::{collection::Collection, offset::Offsets};
    ///
    /// let values = Offsets::<Vec<i32>>::from_parts(vec![1, 2, 3], vec![0, 2, 3]);
    /// assert_eq!(values.owned(0), Some(vec![1, 2]));
    /// ```
    #[must_use]
    pub fn from_parts(data: T, offsets: Storage::For<OffsetItem>) -> Self {
        if let Err(error) = Self::validate(&data, &offsets) {
            match error {
                OffsetsError::Empty => panic!("offsets buffer is empty"),
                OffsetsError::NonZeroFirst { .. } => panic!("first offset is not zero"),
                OffsetsError::Negative { .. } => panic!("offset is negative"),
                OffsetsError::NonMonotonic { .. } => {
                    panic!("offsets are not monotonically increasing")
                }
                OffsetsError::OutOfBounds { .. } => {
                    panic!("last offset exceeds the length of the data")
                }
            }
        }
        Self {
            data,
            offsets,
            _collection: PhantomData,
        }
    }

    /// Checks the invariants shared by [`Offsets::try_from_parts`] and
    /// [`Offsets::from_parts`].
    #[inline]
    fn validate(data: &T, offsets: &Storage::For<OffsetItem>) -> Result<(), OffsetsError> {
        /// Number of adjacent pairs checked per block.
        const BLOCK: usize = 1024;

        let zero = OffsetItem::default();
        let slice = offsets.borrow();
        let (&first, rest) = slice.split_first().ok_or(OffsetsError::Empty)?;
        if first < zero {
            return Err(OffsetsError::Negative { index: 0 });
        }
        if first != zero {
            return Err(OffsetsError::NonZeroFirst {
                first: first.into(),
            });
        }

        // The shifted slices pair each offset with its predecessor, including
        // across block boundaries. Only rescan the first failing block.
        let blocks = slice.chunks(BLOCK).zip(rest.chunks(BLOCK));
        for (block, (previous, current)) in blocks.enumerate() {
            if Self::block_is_sorted(previous, current) {
                continue;
            }
            for (i, (&a, &b)) in previous.iter().zip(current).enumerate() {
                if b < a {
                    let index = block.strict_mul(BLOCK).strict_add(i).strict_add(1);
                    return Err(if b < zero {
                        OffsetsError::Negative { index }
                    } else {
                        OffsetsError::NonMonotonic { index }
                    });
                }
            }
        }
        let last = rest.last().copied().unwrap_or(first);
        let data_len = data.len();
        if last.try_into().is_ok_and(|end: usize| end <= data_len) {
            Ok(())
        } else {
            Err(OffsetsError::OutOfBounds {
                last: last.into(),
                data: data_len,
            })
        }
    }

    /// Checks adjacent pairs without short-circuiting so the loop can vectorize.
    #[inline]
    fn block_is_sorted(previous: &[OffsetItem], current: &[OffsetItem]) -> bool {
        let pairs = previous.iter().zip(current);
        if OffsetItem::SIZE == i32::SIZE {
            // Starting at zero, the first negative offset is also a decrease.
            pairs
                .map(|(a, b)| a <= b)
                .fold(true, core::ops::BitAnd::bitand)
        } else {
            // Some targets lack packed i64 comparisons. Differences between
            // non-negative offsets fit in i64, so a sign bit in either an
            // offset or a difference flags an invalid block.
            pairs.fold(0_i64, |flags, (&a, &b)| {
                let next: i64 = b.into();
                flags | next | next.wrapping_sub(a.into())
            }) >= 0
        }
    }

    /// Returns the data collection and offsets buffer of these [`Offsets`].
    ///
    /// This is the inverse of [`Offsets::try_from_parts`].
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::offset::Offsets;
    ///
    /// let values = Offsets::<Vec<i32>>::try_from_parts(vec![1, 2], vec![0, 2]).unwrap();
    /// assert_eq!(values.into_parts(), (vec![1, 2], vec![0, 2]));
    /// ```
    #[must_use]
    pub fn into_parts(self) -> (T, Storage::For<OffsetItem>) {
        (self.data, self.offsets)
    }
}

impl<T: Collection, OffsetItem: Offset, Storage: Buffer, U> BufferRef
    for Offsets<T, OffsetItem, Storage, U>
{
    type Buffer = Storage::For<OffsetItem>;

    fn buffer_ref(&self) -> &Self::Buffer {
        &self.offsets
    }
}

impl<T: Collection, OffsetItem: Offset, Storage: Buffer, U> ChildRef
    for Offsets<T, OffsetItem, Storage, U>
{
    type Child = T;

    fn child_ref(&self) -> &Self::Child {
        &self.data
    }
}

impl<T: Collection + Copy, OffsetItem: Offset, Storage: Buffer<For<OffsetItem>: Copy>, U> Copy
    for Offsets<T, OffsetItem, Storage, U>
{
}

impl<T: Collection + Clone, OffsetItem: Offset, Storage: Buffer<For<OffsetItem>: Clone>, U> Clone
    for Offsets<T, OffsetItem, Storage, U>
{
    fn clone(&self) -> Self {
        Self {
            data: self.data.clone(),
            offsets: self.offsets.clone(),
            _collection: PhantomData,
        }
    }
}

impl<T: Collection + Debug, OffsetItem: Offset, Storage: Buffer<For<OffsetItem>: Debug>, U> Debug
    for Offsets<T, OffsetItem, Storage, U>
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Offset")
            .field("data", &self.data)
            .field("offsets", &self.offsets)
            .finish()
    }
}

impl<T: Collection, OffsetItem: Offset, Storage: Buffer, U> Default
    for Offsets<T, OffsetItem, Storage, U>
where
    T: Default,
    Storage::For<OffsetItem>: Default + CollectionRealloc<Owned = OffsetItem>,
{
    fn default() -> Self {
        let mut offsets = Storage::For::<OffsetItem>::default();
        offsets.extend(iter::once(OffsetItem::default()));
        Self {
            data: T::default(),
            offsets,
            _collection: PhantomData,
        }
    }
}

impl<
    T: CollectionRealloc,
    OffsetItem: Offset,
    Storage: Buffer,
    U: CollectionAlloc<Owned = T::Owned> + FromIterator<T::Owned>,
> CollectionAllocIn for Offsets<T, OffsetItem, Storage, U>
where
    Storage::For<OffsetItem>: CollectionRealloc<Alloc = T::Alloc>,
{
    type Alloc = T::Alloc;

    fn with_capacity_in(capacity: usize, alloc: Self::Alloc) -> Self {
        let data = T::with_capacity_in(capacity, alloc.clone());
        let mut offsets =
            Storage::For::<OffsetItem>::with_capacity_in(capacity.strict_add(1), alloc);
        offsets.extend(iter::once(OffsetItem::default()));
        Self {
            data,
            offsets,
            _collection: PhantomData,
        }
    }

    fn from_iter_in<I: IntoIterator<Item = Self::Owned>>(iter: I, alloc: Self::Alloc) -> Self {
        let items = iter.into_iter();
        let (capacity, _) = items.size_hint();
        let mut offsets = Self::with_capacity_in(capacity, alloc);
        offsets.extend(items);
        offsets
    }

    fn try_with_capacity_in(capacity: usize, alloc: Self::Alloc) -> Result<Self, TryReserveError> {
        let offset_capacity = capacity
            .checked_add(1)
            .ok_or(TryReserveError::CapacityOverflow)?;
        let data = T::try_with_capacity_in(capacity, alloc.clone())?;
        let mut offsets = Storage::For::<OffsetItem>::try_with_capacity_in(offset_capacity, alloc)?;
        offsets.try_extend(iter::once(OffsetItem::default()))?;
        Ok(Self {
            data,
            offsets,
            _collection: PhantomData,
        })
    }

    fn try_from_iter_in<I: IntoIterator<Item = Self::Owned>>(
        iter: I,
        alloc: Self::Alloc,
    ) -> Result<Self, TryReserveError> {
        let items = iter.into_iter();
        let (capacity, _) = items.size_hint();
        let mut offsets = Self::try_with_capacity_in(capacity, alloc)?;
        offsets.try_extend(items)?;
        Ok(offsets)
    }
}

impl<
    T: CollectionRealloc,
    OffsetItem: Offset,
    Storage: Buffer,
    U: CollectionAlloc<Owned = T::Owned>,
> Extend<U> for Offsets<T, OffsetItem, Storage, U>
where
    Storage::For<OffsetItem>: CollectionRealloc<Owned = OffsetItem>,
{
    /// # Panics
    ///
    /// Panics when an offset does not fit `OffsetItem`, or when the data
    /// reports a length below the last offset after appending to it.
    fn extend<I: IntoIterator<Item = U>>(&mut self, iter: I) {
        let position = self
            .offsets
            .borrow()
            .last()
            .copied()
            .expect("at least one value in the offsets buffer");

        // Drop any data beyond the last offset (e.g. an unreferenced suffix)
        // so appended items are addressed correctly.
        self.data.truncate(position.as_usize());

        let mut previous = position;
        iter.into_iter().for_each(|collection| {
            self.data.reserve(collection.len());
            self.data.extend(collection.into_iter_owned());
            // Derive the offset from the data appended, not from the item's
            // reported length.
            let next_position = OffsetItem::try_from(self.data.len()).expect("overflow");
            assert!(next_position >= previous, "data length decreased");
            previous = next_position;
            self.offsets.extend(iter::once(next_position));
        });
    }
}

impl<
    T: CollectionRealloc,
    OffsetItem: Offset,
    Storage: Buffer,
    U: CollectionAlloc<Owned = T::Owned>,
> FromIterator<U> for Offsets<T, OffsetItem, Storage, U>
where
    T: Default,
    Storage::For<OffsetItem>: Default + CollectionRealloc<Owned = OffsetItem>,
{
    fn from_iter<I: IntoIterator<Item = U>>(iter: I) -> Self {
        let mut offsets = Self::default();
        offsets.extend(iter);
        offsets
    }
}

impl<T: Collection, OffsetItem: Offset, Storage: Buffer, U> Length
    for Offsets<T, OffsetItem, Storage, U>
{
    fn len(&self) -> usize {
        self.offsets.len().strict_sub(1)
    }
}

impl<T: Collection, OffsetItem: Offset, Storage: Buffer, U: FromIterator<T::Owned>> Collection
    for Offsets<T, OffsetItem, Storage, U>
{
    type View<'collection>
        = OffsetView<'collection, T, OffsetItem, Storage, U>
    where
        Self: 'collection;

    type Owned = U;

    fn view(&self, index: usize) -> Option<Self::View<'_>> {
        let start = self.offsets.owned(index)?;
        let end = self.offsets.owned(index.checked_add(1)?)?;
        Some(self.view_between(start, end))
    }

    type OwnedRange<'collection>
        = IndexedOwnedRange<'collection, Self>
    where
        Self: 'collection;

    #[inline]
    fn iter_owned_range(&self, range: Range<usize>) -> Self::OwnedRange<'_> {
        self.indexed_owned_range(range)
    }

    type Iter<'collection>
        = OffsetIter<'collection, T, OffsetItem, Storage, U>
    where
        Self: 'collection;

    fn iter_views(&self) -> Self::Iter<'_> {
        let offsets = self.offsets.borrow();
        OffsetIter {
            collection: self,
            bounds: offsets.iter().zip(offsets.get(1..).unwrap_or_default()),
        }
    }

    type IntoIter = OffsetIntoIter<T, OffsetItem, Storage, U>;

    fn into_iter_owned(self) -> Self::IntoIter {
        let Self { data, offsets, .. } = self;
        let mut iter = offsets.into_iter_owned();
        let position = iter
            .next()
            .expect("offset buffer must have at least one value");
        OffsetIntoIter {
            data,
            offsets: iter,
            position,
            _collection: PhantomData,
        }
    }
}

impl<
    T: CollectionRealloc,
    OffsetItem: Offset,
    Storage: Buffer,
    U: CollectionAlloc<Owned = T::Owned> + FromIterator<T::Owned>,
> CollectionRealloc for Offsets<T, OffsetItem, Storage, U>
where
    Storage::For<OffsetItem>: CollectionRealloc<Alloc = T::Alloc>,
{
    fn allocator(&self) -> Self::Alloc {
        self.data.allocator()
    }

    fn try_reserve(&mut self, additional: usize) -> Result<(), TryReserveError> {
        // This is only enough for collections with len 1
        self.data.try_reserve(additional)?;
        self.offsets.try_reserve(additional)
    }

    /// # Panics
    ///
    /// Panics when the data reports a length below the last offset after
    /// appending to it.
    fn try_extend<I: IntoIterator<Item = Self::Owned>>(
        &mut self,
        iter: I,
    ) -> Result<(), TryReserveError> {
        let rows = self.len();
        let mut previous = self
            .offsets
            .borrow()
            .last()
            .copied()
            .expect("at least one value in the offsets buffer");
        let data_len = previous.as_usize();
        self.data.truncate(data_len);

        for collection in iter {
            let appended = self
                .data
                .try_extend(collection.into_iter_owned())
                .and_then(|()| {
                    OffsetItem::try_from(self.data.len())
                        .map_err(|_| TryReserveError::CapacityOverflow)
                })
                .and_then(|next_position| {
                    assert!(next_position >= previous, "data length decreased");
                    previous = next_position;
                    self.offsets.try_extend(iter::once(next_position))
                });
            if let Err(error) = appended {
                self.offsets.truncate(rows.strict_add(1));
                self.data.truncate(data_len);
                return Err(error);
            }
        }
        Ok(())
    }

    fn reserve(&mut self, additional: usize) {
        // This is only enough for collections with len 1
        self.data.reserve(additional);
        self.offsets.reserve(additional);
    }

    fn truncate(&mut self, len: usize) {
        // Keep `len` lists: `len + 1` offsets and the data they reference.
        if len < self.len()
            && let Some(end) = self.offsets.owned(len)
        {
            self.offsets.truncate(len.strict_add(1));
            self.data.truncate(end.as_usize());
        }
    }
}

/// A borrowing iterator over the items in an [`Offsets`] collection.
///
/// Each item's bounds are a pair of adjacent offsets, read directly from the
/// offsets buffer.
///
/// # Examples
///
/// ```
/// use narrow::{buffer::VecBuffer, collection::{Collection, owned::IntoOwned}, offset::{OffsetIter, Offsets}};
///
/// let values = [vec![1, 2], vec![3]].into_iter().collect::<Offsets<Vec<i32>>>();
/// let mut iter: OffsetIter<'_, Vec<i32>, i32, VecBuffer, Vec<i32>> = values.iter_views();
/// assert_eq!(iter.len(), 2);
/// assert_eq!(iter.next_back().map(IntoOwned::into_owned), Some(vec![3]));
/// ```
pub struct OffsetIter<'collection, T: Collection, OffsetItem: Offset, Storage: Buffer, U> {
    collection: &'collection Offsets<T, OffsetItem, Storage, U>,
    /// The start and end offset of each remaining item.
    bounds: Zip<slice::Iter<'collection, OffsetItem>, slice::Iter<'collection, OffsetItem>>,
}

impl<T: Collection, OffsetItem: Offset, Storage: Buffer, U> Clone
    for OffsetIter<'_, T, OffsetItem, Storage, U>
{
    fn clone(&self) -> Self {
        Self {
            collection: self.collection,
            bounds: self.bounds.clone(),
        }
    }
}

impl<T: Collection, OffsetItem: Offset, Storage: Buffer, U> Debug
    for OffsetIter<'_, T, OffsetItem, Storage, U>
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OffsetIter")
            .field("remaining", &self.bounds.len())
            .finish_non_exhaustive()
    }
}

impl<'collection, T: Collection, OffsetItem: Offset, Storage: Buffer, U> Iterator
    for OffsetIter<'collection, T, OffsetItem, Storage, U>
{
    type Item = OffsetView<'collection, T, OffsetItem, Storage, U>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.bounds
            .next()
            .map(|(&start, &end)| self.collection.view_between(start, end))
    }

    #[inline]
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        self.bounds
            .nth(n)
            .map(|(&start, &end)| self.collection.view_between(start, end))
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.bounds.size_hint()
    }

    #[inline]
    fn fold<B, F: FnMut(B, Self::Item) -> B>(self, init: B, mut f: F) -> B {
        let collection = self.collection;
        self.bounds.fold(init, |acc, (&start, &end)| {
            f(acc, collection.view_between(start, end))
        })
    }
}

impl<T: Collection, OffsetItem: Offset, Storage: Buffer, U> DoubleEndedIterator
    for OffsetIter<'_, T, OffsetItem, Storage, U>
{
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        self.bounds
            .next_back()
            .map(|(&start, &end)| self.collection.view_between(start, end))
    }

    #[inline]
    fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
        self.bounds
            .nth_back(n)
            .map(|(&start, &end)| self.collection.view_between(start, end))
    }
}

impl<T: Collection, OffsetItem: Offset, Storage: Buffer, U> ExactSizeIterator
    for OffsetIter<'_, T, OffsetItem, Storage, U>
{
}

impl<T: Collection, OffsetItem: Offset, Storage: Buffer, U> FusedIterator
    for OffsetIter<'_, T, OffsetItem, Storage, U>
{
}

#[expect(missing_debug_implementations)]
/// An owning iterator over the items in an [`Offsets`] collection.
///
/// Consuming the offset buffer turns each adjacent boundary into one owned `U`
/// while retaining the compact flat child representation until values are
/// requested.
///
/// # Examples
///
/// ```
/// use narrow::{buffer::VecBuffer, collection::Collection, offset::{OffsetIntoIter, Offsets}};
///
/// let values = [vec![1, 2]].into_iter().collect::<Offsets<Vec<i32>>>();
/// let iter: OffsetIntoIter<Vec<i32>, i32, VecBuffer, Vec<i32>> = values.into_iter_owned();
/// assert_eq!(iter.len(), 1);
/// assert_eq!(iter.collect::<Vec<_>>(), [vec![1, 2]]);
/// ```
pub struct OffsetIntoIter<T: Collection, OffsetItem: Offset, Storage: Buffer, U> {
    data: T,
    offsets: <Storage::For<OffsetItem> as Collection>::IntoIter,
    position: OffsetItem,
    _collection: PhantomData<U>,
}

/// Returns the owned item between the `start` and `end` offsets in `data`.
fn owned_between<T: Collection, OffsetItem: Offset, U: FromIterator<T::Owned>>(
    data: &T,
    start: OffsetItem,
    end: OffsetItem,
) -> U {
    if start == end {
        iter::empty().collect()
    } else {
        data.iter_owned_range(start.as_usize()..end.as_usize())
            .collect()
    }
}

impl<T: Collection, OffsetItem: Offset, Storage: Buffer, U: FromIterator<T::Owned>> Iterator
    for OffsetIntoIter<T, OffsetItem, Storage, U>
{
    type Item = U;

    fn next(&mut self) -> Option<Self::Item> {
        let end = self.offsets.next()?;
        let start = mem::replace(&mut self.position, end);
        Some(owned_between(&self.data, start, end))
    }

    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        if let Some(skip) = n.checked_sub(1) {
            self.position = self.offsets.nth(skip)?;
        }
        self.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len(), Some(self.len()))
    }

    fn fold<B, F: FnMut(B, Self::Item) -> B>(self, init: B, mut f: F) -> B {
        let Self {
            data,
            offsets,
            position,
            ..
        } = self;
        offsets
            .fold((init, position), |(acc, start), end| {
                (f(acc, owned_between(&data, start, end)), end)
            })
            .0
    }
}

impl<T: Collection, OffsetItem: Offset, Storage: Buffer, U: FromIterator<T::Owned>>
    ExactSizeIterator for OffsetIntoIter<T, OffsetItem, Storage, U>
{
    fn len(&self) -> usize {
        self.offsets.len()
    }
}

/// A borrowed view of one item in an [`Offsets`] collection.
///
/// The view is represented by a range into the collection's flat data and
/// remains valid only while the collection is borrowed.
///
/// Keeping only a range and a reference avoids allocating a temporary
/// container when reading a variable-size item.
///
/// # Examples
///
/// ```
/// use narrow::{buffer::VecBuffer, collection::{Collection, owned::IntoOwned}, length::Length, offset::{OffsetView, Offsets}};
///
/// let values = [vec![1, 2]].into_iter().collect::<Offsets<Vec<i32>>>();
/// let view: OffsetView<'_, Vec<i32>, i32, VecBuffer, Vec<i32>> = values.view(0).unwrap();
/// assert_eq!(view.len(), 2);
/// assert!(<_ as PartialEq<Vec<_>>>::eq(&view, &vec![1, 2]));
/// assert_eq!(view.into_owned(), vec![1, 2]);
/// ```
pub struct OffsetView<'collection, T: Collection, OffsetItem: Offset, Storage: Buffer, U> {
    collection: &'collection Offsets<T, OffsetItem, Storage, U>,
    start: usize,
    end: usize,
}

impl<T: for<'any> Collection<View<'any>: Debug>, OffsetItem: Offset, Storage: Buffer, U> Debug
    for OffsetView<'_, T, OffsetItem, Storage, U>
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OffsetView")
            .field("offset", &(self.start..self.end))
            .finish_non_exhaustive()
    }
}

impl<T: Collection, OffsetItem: Offset, Storage: Buffer, U> Clone
    for OffsetView<'_, T, OffsetItem, Storage, U>
{
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Collection, OffsetItem: Offset, Storage: Buffer, U> Copy
    for OffsetView<'_, T, OffsetItem, Storage, U>
{
}

impl<C: Collection, T: Collection, OffsetItem: Offset, Storage: Buffer, U> PartialEq<C>
    for OffsetView<'_, T, OffsetItem, Storage, U>
where
    for<'any, 'other> T::View<'any>: PartialEq<C::View<'other>>,
{
    fn eq(&self, other: &C) -> bool {
        self.len() == other.len()
            && self
                .iter_views()
                .zip(other.iter_views())
                .all(|(a, b)| a == b)
    }
}

impl<T: Collection, OffsetItem: Offset, Storage: Buffer, U: FromIterator<T::Owned>> IntoOwned<U>
    for OffsetView<'_, T, OffsetItem, Storage, U>
{
    #[inline]
    fn into_owned(self) -> U {
        if self.start == self.end {
            iter::empty().collect()
        } else {
            self.into_iter_owned().collect()
        }
    }
}

impl<T: Collection, OffsetItem: Offset, Storage: Buffer, U> Length
    for OffsetView<'_, T, OffsetItem, Storage, U>
{
    fn len(&self) -> usize {
        self.end.strict_sub(self.start)
    }
}

impl<'collection, T: Collection, OffsetItem: Offset, Storage: Buffer, U> Collection
    for OffsetView<'collection, T, OffsetItem, Storage, U>
{
    type View<'view>
        = <T as Collection>::View<'collection>
    where
        Self: 'view;

    type Owned = T::Owned;

    fn view(&self, index: usize) -> Option<Self::View<'_>> {
        let idx = self.start.checked_add(index)?;
        if idx < self.end {
            self.collection.data.view(idx)
        } else {
            None
        }
    }

    type OwnedRange<'view>
        = T::OwnedRange<'collection>
    where
        Self: 'view;

    #[inline]
    fn iter_owned_range(&self, range: Range<usize>) -> Self::OwnedRange<'_> {
        assert!(
            range.start <= range.end && range.end <= self.len(),
            "invalid range"
        );
        Self {
            collection: self.collection,
            start: self.start.strict_add(range.start),
            end: self.start.strict_add(range.end),
        }
        .into_iter_owned()
    }

    type Iter<'view>
        = OffsetViewIter<'collection, T>
    where
        Self: 'view;

    fn iter_views(&self) -> Self::Iter<'_> {
        OffsetViewIter {
            data: &self.collection.data,
            indices: self.start..self.end,
        }
    }

    type IntoIter = T::OwnedRange<'collection>;

    /// Iterates over the row's owned values using the child collection's range iterator.
    ///
    /// The child receives the entire row when this iterator is created, even
    /// if the caller consumes only a prefix.
    ///
    /// # Panics
    ///
    /// If the child has shrunk since construction, a nonempty row that no
    /// longer fits can panic before the first item is read.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::{collection::Collection, offset::Offsets};
    ///
    /// let lists = [vec![1], vec![2, 3]].into_iter().collect::<Offsets<Vec<i32>>>();
    /// let mut values = vec![1];
    /// values.extend(lists.view(1).unwrap().into_iter_owned());
    /// assert_eq!(values, [1, 2, 3]);
    /// ```
    #[inline]
    fn into_iter_owned(self) -> Self::IntoIter {
        // An empty row stays empty even if the child has since shrunk.
        let range = if self.start == self.end {
            0..0
        } else {
            self.start..self.end
        };
        self.collection.data.iter_owned_range(range)
    }
}

/// An iterator over the values of one item in an [`Offsets`] collection,
/// returned by iterating an [`OffsetView`].
///
/// # Examples
///
/// ```
/// use narrow::{collection::Collection, offset::{OffsetViewIter, Offsets}};
///
/// let values = [vec![1, 2, 3]].into_iter().collect::<Offsets<Vec<i32>>>();
/// let item = values.view(0).unwrap();
/// let iter: OffsetViewIter<'_, Vec<i32>> = item.iter_views();
/// assert_eq!(iter.rev().collect::<Vec<_>>(), [3, 2, 1]);
/// ```
pub struct OffsetViewIter<'collection, T: Collection> {
    data: &'collection T,
    /// The indices in `data` of the values that remain to be yielded.
    indices: Range<usize>,
}

impl<T: Collection> Clone for OffsetViewIter<'_, T> {
    fn clone(&self) -> Self {
        Self {
            data: self.data,
            indices: self.indices.clone(),
        }
    }
}

impl<T: Collection> Debug for OffsetViewIter<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OffsetViewIter")
            .field("indices", &self.indices)
            .finish_non_exhaustive()
    }
}

/// [`Offsets`] guarantees that its offsets are within its data, so every index
/// in `indices` has a view. Should one be missing, `next` ends early instead of
/// panicking, while `fold` stops at the data's length when it starts and
/// panics on a missing view before it.
impl<'collection, T: Collection> Iterator for OffsetViewIter<'collection, T> {
    type Item = T::View<'collection>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.indices.next().and_then(|index| self.data.view(index))
    }

    #[inline]
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        self.indices.nth(n).and_then(|index| self.data.view(index))
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.indices.size_hint()
    }

    #[inline]
    fn fold<B, F: FnMut(B, Self::Item) -> B>(self, init: B, mut f: F) -> B {
        let data = self.data;
        let end = self.indices.end.min(data.len());
        (self.indices.start..end).fold(init, |acc, index| {
            f(acc, data.view(index).expect("index within the data"))
        })
    }
}

impl<T: Collection> DoubleEndedIterator for OffsetViewIter<'_, T> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        self.indices
            .next_back()
            .and_then(|index| self.data.view(index))
    }

    #[inline]
    fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
        self.indices
            .nth_back(n)
            .and_then(|index| self.data.view(index))
    }
}

impl<T: Collection> ExactSizeIterator for OffsetViewIter<'_, T> {}

impl<T: Collection> FusedIterator for OffsetViewIter<'_, T> {}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::{alloc::Global, vec};

    use super::*;
    use crate::array::Array;

    #[test]
    fn default_len() {
        let offsets: Offsets<Vec<u8>> = Offsets::default();
        assert_eq!(offsets.len(), 0);
        assert_eq!(offsets.data.len(), 0);
        assert_eq!(offsets.offsets.len(), 1);
        assert_eq!(offsets.into_iter_owned().len(), 0);
    }

    #[test]
    fn iterator_size() {
        let a = [vec![42]]
            .into_iter()
            .collect::<Offsets<Vec<_>>>()
            .into_iter_owned();
        assert_eq!(a.size_hint(), (1, Some(1)));
        assert_eq!(a.len(), 1);

        let b = [vec![42, 1]]
            .into_iter()
            .collect::<Offsets<Vec<_>>>()
            .into_iter_owned();
        assert_eq!(b.size_hint(), (1, Some(1)));
        assert_eq!(b.len(), 1);

        let c = [vec![42, 1], vec![2]]
            .into_iter()
            .collect::<Offsets<Vec<_>>>()
            .into_iter_owned();
        assert_eq!(c.size_hint(), (2, Some(2)));
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn compare_offset_view() {
        let collection = [vec![42], vec![0]].into_iter().collect();
        let view: OffsetView<Vec<u8>, i32, VecBuffer, Vec<u8>> = OffsetView {
            collection: &collection,
            start: 0,
            end: 1,
        };
        assert!(<_ as PartialEq<Vec<_>>>::eq(&view, &vec![42]));
    }

    #[test]
    fn try_from_parts() {
        let offsets = Offsets::<Vec<i32>>::try_from_parts(vec![1, 2, 3, 4, 5], vec![0, 2, 3, 4, 5])
            .expect("valid parts");
        assert_eq!(offsets.len(), 4);
        let (data, offsets_buffer) = offsets.into_parts();
        assert_eq!(data, vec![1, 2, 3, 4, 5]);
        assert_eq!(offsets_buffer, vec![0, 2, 3, 4, 5]);
    }

    #[test]
    fn try_from_parts_empty() {
        let error =
            Offsets::<Vec<i32>>::try_from_parts(vec![1], vec![]).expect_err("empty offsets");
        assert_eq!(error, OffsetsError::Empty);
    }

    #[test]
    fn try_from_parts_non_zero_first() {
        let error = Offsets::<Vec<i32>>::try_from_parts(vec![1, 2], vec![1, 2])
            .expect_err("non-zero first offset");
        assert_eq!(error, OffsetsError::NonZeroFirst { first: 1 });
    }

    #[test]
    fn try_from_parts_negative() {
        let error =
            Offsets::<Vec<i32>>::try_from_parts(vec![1, 2], vec![-1, 0]).expect_err("negative");
        assert_eq!(error, OffsetsError::Negative { index: 0 });
    }

    #[test]
    fn try_from_parts_non_monotonic() {
        let error = Offsets::<Vec<i32>>::try_from_parts(vec![1, 2, 3], vec![0, 2, 1])
            .expect_err("non-monotonic");
        assert_eq!(error, OffsetsError::NonMonotonic { index: 2 });
    }

    #[test]
    fn try_from_parts_out_of_bounds() {
        let error =
            Offsets::<Vec<i32>>::try_from_parts(vec![1, 2], vec![0, 5]).expect_err("out of bounds");
        assert_eq!(error, OffsetsError::OutOfBounds { last: 5, data: 2 });
    }

    #[test]
    fn try_from_parts_large_offsets() {
        const LARGE: i64 = 1 << 40;
        let error = |offsets: Vec<i64>| {
            Offsets::<Vec<u8>, i64>::try_from_parts(vec![], offsets).expect_err("invalid offsets")
        };
        assert_eq!(error(vec![]), OffsetsError::Empty);
        assert_eq!(
            error(vec![LARGE]),
            OffsetsError::NonZeroFirst { first: LARGE }
        );
        assert_eq!(error(vec![-LARGE]), OffsetsError::Negative { index: 0 });
        assert_eq!(
            error(vec![0, LARGE, -1]),
            OffsetsError::Negative { index: 2 }
        );
        assert_eq!(
            error(vec![0, LARGE, 1]),
            OffsetsError::NonMonotonic { index: 2 }
        );
        assert_eq!(
            error(vec![0, LARGE]),
            OffsetsError::OutOfBounds {
                last: LARGE,
                data: 0
            }
        );
        assert_eq!(
            error(vec![0, i64::MAX]),
            OffsetsError::OutOfBounds {
                last: i64::MAX,
                data: 0
            }
        );
    }

    /// Validates offsets one at a time, returning the first error.
    fn validate_scalar<O: Offset>(data_len: usize, offsets: &[O]) -> Result<(), OffsetsError> {
        let zero = O::default();
        let (&first, rest) = offsets.split_first().ok_or(OffsetsError::Empty)?;
        if first < zero {
            return Err(OffsetsError::Negative { index: 0 });
        }
        if first != zero {
            return Err(OffsetsError::NonZeroFirst {
                first: first.into(),
            });
        }
        let mut last = first;
        for (index, &current) in (1..).zip(rest) {
            if current < last {
                return Err(if current < zero {
                    OffsetsError::Negative { index }
                } else {
                    OffsetsError::NonMonotonic { index }
                });
            }
            last = current;
        }
        if last.try_into().is_ok_and(|end: usize| end <= data_len) {
            Ok(())
        } else {
            Err(OffsetsError::OutOfBounds {
                last: last.into(),
                data: data_len,
            })
        }
    }

    /// Runs [`check_validate_lengths`] for lengths around block boundaries.
    fn check_validate<O: Offset + Debug + TryFrom<i64>>(changes: &[(usize, i64)]) {
        check_validate_lengths::<O>(
            [1, 2, 3, 1023, 1024, 1025, 1026, 2047, 2048, 2049, 3000],
            |_| changes.to_vec(),
        );
    }

    /// Checks that [`Offsets::try_from_parts`] agrees with [`validate_scalar`]
    /// for the offsets `0..len` of each length, with the `(index, offset)`
    /// changes for that length applied, and data of `len - 1` and `len - 2`
    /// values.
    fn check_validate_lengths<O: Offset + Debug + TryFrom<i64>>(
        lengths: impl IntoIterator<Item = usize>,
        changes: impl Fn(usize) -> Vec<(usize, i64)>,
    ) {
        for len in lengths {
            let offset = |value: i64| O::try_from(value).ok().expect("offset fits");
            let mut offsets = (0..len)
                .map(|index| O::try_from(index).expect("offset fits"))
                .collect::<Vec<_>>();
            for (index, value) in changes(len) {
                if let Some(slot) = offsets.get_mut(index) {
                    *slot = offset(value);
                }
            }
            for data_len in [len.saturating_sub(1), len.saturating_sub(2)] {
                let expected = validate_scalar(data_len, &offsets);
                let actual =
                    Offsets::<Vec<u8>, O>::try_from_parts(vec![0; data_len], offsets.clone())
                        .map(|_| ());
                assert_eq!(actual, expected, "{offsets:?} with {data_len} values");
            }
        }
    }

    /// Runs [`check_validate`] for crafted changes around block boundaries.
    fn check_validate_changes<O: Offset + Debug + TryFrom<i64>>() {
        check_validate::<O>(&[]);
        check_validate::<O>(&[(0, 1)]);
        check_validate::<O>(&[(0, -1)]);
        check_validate::<O>(&[(1000, 0), (1030, -1)]);
        check_validate::<O>(&[(1025, 0), (1030, -1)]);
        check_validate::<O>(&[(1030, -1), (1031, 0)]);
        for index in [1, 2, 1022, 1023, 1024, 1025, 1026, 2047, 2048, 2049, 2999] {
            let at = i64::try_from(index).expect("index fits");
            check_validate::<O>(&[(index, -1)]);
            check_validate::<O>(&[(index, 0)]);
            check_validate::<O>(&[(index, at.strict_add(2))]);
            check_validate::<O>(&[(index, at.strict_add(4000))]);
            check_validate::<O>(&[(index, at.strict_sub(1))]);
            check_validate::<O>(&[(index, -1), (index.strict_add(1), 0)]);
            check_validate::<O>(&[(index, i64::from(i32::MIN))]);
        }
    }

    #[test]
    fn try_from_parts_extreme_offsets() {
        let error32 = |offsets: Vec<i32>| {
            Offsets::<Vec<u8>>::try_from_parts(vec![], offsets).expect_err("invalid offsets")
        };
        assert_eq!(
            error32(vec![0, i32::MAX, i32::MIN]),
            OffsetsError::Negative { index: 2 }
        );
        assert_eq!(
            error32(vec![0, i32::MAX, -2]),
            OffsetsError::Negative { index: 2 }
        );
        let error64 = |offsets: Vec<i64>| {
            Offsets::<Vec<u8>, i64>::try_from_parts(vec![], offsets).expect_err("invalid offsets")
        };
        assert_eq!(
            error64(vec![0, i64::MAX, i64::MIN]),
            OffsetsError::Negative { index: 2 }
        );
        assert_eq!(
            error64(vec![0, i64::MAX, -2]),
            OffsetsError::Negative { index: 2 }
        );
        assert_eq!(
            error64(vec![0, i64::MAX, 0]),
            OffsetsError::NonMonotonic { index: 2 }
        );

        // The difference across the block boundary wraps to one. Only the
        // sign of the offsets reveals the error in the second block.
        let mut offsets = vec![0; 1024];
        offsets.push(i64::MAX);
        offsets.resize(2049, i64::MIN);
        assert_eq!(error64(offsets), OffsetsError::Negative { index: 1025 });
    }

    #[test]
    fn try_from_parts_matches_scalar_validation() {
        check_validate_changes::<i32>();
        check_validate_changes::<i64>();
    }

    #[test]
    fn try_from_parts_matches_scalar_validation_every_length() {
        let last = |len: usize| len.saturating_sub(1);
        check_validate_lengths::<i32>(1..=2100, |_| vec![]);
        check_validate_lengths::<i32>(1..=2100, |len| vec![(last(len), -1)]);
        check_validate_lengths::<i32>(1..=2100, |len| vec![(last(len), 0)]);
        check_validate_lengths::<i64>(1..=2100, |len| vec![(last(len), 0)]);
    }

    #[test]
    #[should_panic(expected = "last offset exceeds the length of the data")]
    fn from_parts_large_offset_out_of_bounds() {
        let _ = Offsets::<Vec<u8>, i64>::from_parts(vec![], vec![0, 1 << 40]);
    }

    #[test]
    fn from_parts() {
        let offsets = Offsets::<Vec<i32>>::from_parts(vec![1, 2, 3], vec![0, 2, 3]);
        assert_eq!(offsets.owned(0), Some(vec![1, 2]));
        assert_eq!(offsets.owned(1), Some(vec![3]));
    }

    #[test]
    #[should_panic(expected = "last offset exceeds the length of the data")]
    fn from_parts_out_of_bounds() {
        let _ = Offsets::<Vec<i32>>::from_parts(vec![1, 2], vec![0, 5]);
    }

    #[test]
    #[should_panic(expected = "offsets are not monotonically increasing")]
    fn from_parts_non_monotonic() {
        let _ = Offsets::<Vec<i32>>::from_parts(vec![1, 2, 3], vec![0, 2, 1]);
    }

    #[test]
    fn truncate() {
        let mut offsets = [vec![1, 2], vec![3], vec![4, 5, 6]]
            .into_iter()
            .collect::<Offsets<Vec<i32>>>();
        assert_eq!(offsets.len(), 3);
        offsets.truncate(1);
        assert_eq!(offsets.len(), 1);
        assert_eq!(offsets.owned(0), Some(vec![1, 2]));
        assert_eq!(offsets.owned(1), None);
    }

    #[test]
    fn extend_reconciles_trailing_data() {
        // Offsets referencing only the first list, with an unreferenced
        // trailing element (`99`) in the data buffer.
        let mut offsets: Offsets<Vec<i32>> = Offsets {
            data: vec![1, 2, 99],
            offsets: vec![0, 2],
            _collection: PhantomData,
        };
        assert_eq!(offsets.len(), 1);
        assert_eq!(offsets.owned(0), Some(vec![1, 2]));
        // Appending must overwrite the unreferenced trailing data, not append
        // past it.
        offsets.extend([vec![3]]);
        assert_eq!(offsets.len(), 2);
        assert_eq!(offsets.owned(1), Some(vec![3]));
    }

    /// A list whose [`Length::len`] reports `len` instead of the number of
    /// values it yields.
    #[derive(Debug, Default)]
    struct MisreportedLen {
        values: Vec<i32>,
        len: usize,
    }

    impl Length for MisreportedLen {
        fn len(&self) -> usize {
            self.len
        }
    }

    impl Collection for MisreportedLen {
        type View<'collection> = i32;
        type Owned = i32;

        fn view(&self, index: usize) -> Option<Self::View<'_>> {
            self.values.get(index).copied()
        }

        type OwnedRange<'a> = IndexedOwnedRange<'a, Self>;

        fn iter_owned_range(&self, range: Range<usize>) -> Self::OwnedRange<'_> {
            self.indexed_owned_range(range)
        }

        type Iter<'collection> = iter::Copied<slice::Iter<'collection, i32>>;

        fn iter_views(&self) -> Self::Iter<'_> {
            self.values.iter().copied()
        }

        type IntoIter = alloc::vec::IntoIter<i32>;

        fn into_iter_owned(self) -> Self::IntoIter {
            self.values.into_iter()
        }
    }

    impl FromIterator<i32> for MisreportedLen {
        fn from_iter<I: IntoIterator<Item = i32>>(iter: I) -> Self {
            let values = iter.into_iter().collect::<Vec<_>>();
            let len = values.len();
            Self { values, len }
        }
    }

    impl CollectionAllocIn for MisreportedLen {
        type Alloc = Global;

        fn with_capacity_in(capacity: usize, _alloc: Self::Alloc) -> Self {
            Self {
                values: Vec::with_capacity(capacity),
                len: 0,
            }
        }

        fn from_iter_in<I: IntoIterator<Item = Self::Owned>>(iter: I, _alloc: Self::Alloc) -> Self {
            iter.into_iter().collect()
        }

        fn try_with_capacity_in(
            capacity: usize,
            _alloc: Self::Alloc,
        ) -> Result<Self, TryReserveError> {
            Ok(Self::with_capacity_in(capacity, Global))
        }

        fn try_from_iter_in<I: IntoIterator<Item = Self::Owned>>(
            iter: I,
            _alloc: Self::Alloc,
        ) -> Result<Self, TryReserveError> {
            Ok(iter.into_iter().collect())
        }
    }

    #[test]
    fn extend_ignores_misreported_len() {
        type Lists = Offsets<Vec<i32>, i32, VecBuffer, MisreportedLen>;
        let lists = || {
            [
                MisreportedLen {
                    values: vec![1],
                    len: 1000,
                },
                MisreportedLen {
                    values: vec![2, 3, 4],
                    len: 1,
                },
                MisreportedLen {
                    values: vec![5],
                    len: 0,
                },
            ]
        };
        let check = |built: Lists| {
            let (data, offsets) = built.into_parts();
            let validated = Lists::try_from_parts(data, offsets).expect("valid offsets");
            assert_eq!(validated.view(1).map(|view| view.len()), Some(3));
            assert_eq!(
                validated
                    .into_iter_owned()
                    .map(|list| list.values)
                    .collect::<Vec<_>>(),
                [vec![1], vec![2, 3, 4], vec![5]]
            );
        };

        check(lists().into_iter().collect());

        let mut extended = Lists::default();
        extended.extend(lists());
        check(extended);

        let mut try_extended = Lists::default();
        try_extended
            .try_extend(lists())
            .expect("no allocation failure");
        check(try_extended);
    }

    /// Data that reports half the values it holds as its length when
    /// `HALVE` is set, so its length can decrease while values are appended,
    /// adds `EXTRA` to its reported length, and whose `try_extend` fails once
    /// it holds more than `LIMIT` values.
    #[derive(Debug, Default)]
    struct Misbehaving<const HALVE: bool, const LIMIT: usize, const EXTRA: usize = 0>(Vec<i32>);

    /// Data whose length decreases when it is truncated and appended to.
    type HalfLen = Misbehaving<true, { usize::MAX }>;

    impl<const HALVE: bool, const LIMIT: usize, const EXTRA: usize> Length
        for Misbehaving<HALVE, LIMIT, EXTRA>
    {
        fn len(&self) -> usize {
            let len = if HALVE {
                self.0.len() / 2
            } else {
                self.0.len()
            };
            len.strict_add(EXTRA)
        }
    }

    impl<const HALVE: bool, const LIMIT: usize, const EXTRA: usize> Collection
        for Misbehaving<HALVE, LIMIT, EXTRA>
    {
        type View<'collection> = i32;
        type Owned = i32;

        fn view(&self, index: usize) -> Option<Self::View<'_>> {
            self.0.get(index).copied()
        }

        type OwnedRange<'a> = IndexedOwnedRange<'a, Self>;

        fn iter_owned_range(&self, range: Range<usize>) -> Self::OwnedRange<'_> {
            self.indexed_owned_range(range)
        }

        type Iter<'collection> = iter::Copied<slice::Iter<'collection, i32>>;

        fn iter_views(&self) -> Self::Iter<'_> {
            self.0.iter().copied()
        }

        type IntoIter = alloc::vec::IntoIter<i32>;

        fn into_iter_owned(self) -> Self::IntoIter {
            self.0.into_iter()
        }
    }

    impl<const HALVE: bool, const LIMIT: usize, const EXTRA: usize> Extend<i32>
        for Misbehaving<HALVE, LIMIT, EXTRA>
    {
        fn extend<I: IntoIterator<Item = i32>>(&mut self, iter: I) {
            self.0.extend(iter);
        }
    }

    impl<const HALVE: bool, const LIMIT: usize, const EXTRA: usize> CollectionAllocIn
        for Misbehaving<HALVE, LIMIT, EXTRA>
    {
        type Alloc = Global;

        fn with_capacity_in(capacity: usize, _alloc: Self::Alloc) -> Self {
            Self(Vec::with_capacity(capacity))
        }

        fn from_iter_in<I: IntoIterator<Item = Self::Owned>>(iter: I, _alloc: Self::Alloc) -> Self {
            Self(iter.into_iter().collect())
        }

        fn try_with_capacity_in(
            capacity: usize,
            _alloc: Self::Alloc,
        ) -> Result<Self, TryReserveError> {
            Ok(Self::with_capacity_in(capacity, Global))
        }

        fn try_from_iter_in<I: IntoIterator<Item = Self::Owned>>(
            iter: I,
            _alloc: Self::Alloc,
        ) -> Result<Self, TryReserveError> {
            Ok(Self::from_iter_in(iter, Global))
        }
    }

    impl<const HALVE: bool, const LIMIT: usize, const EXTRA: usize> CollectionRealloc
        for Misbehaving<HALVE, LIMIT, EXTRA>
    {
        fn allocator(&self) -> Self::Alloc {
            Global
        }

        fn try_reserve(&mut self, additional: usize) -> Result<(), TryReserveError> {
            crate::collection::vec::try_reserve(&mut self.0, additional)
        }

        fn try_extend<I: IntoIterator<Item = Self::Owned>>(
            &mut self,
            iter: I,
        ) -> Result<(), TryReserveError> {
            self.0.extend(iter);
            if self.0.len() > LIMIT {
                Err(TryReserveError::AllocError(core::alloc::AllocError))
            } else {
                Ok(())
            }
        }

        fn reserve(&mut self, additional: usize) {
            self.0.reserve(additional);
        }

        fn truncate(&mut self, len: usize) {
            self.0.truncate(len);
        }
    }

    #[test]
    fn appending_panics_when_data_length_decreases() {
        extern crate std;
        use std::panic::{AssertUnwindSafe, catch_unwind};

        for fallible in [false, true] {
            // The offsets end at 2 while the data holds 4 values, so
            // appending truncates the data to 2 values, which report a
            // length of 1.
            let mut offsets = Offsets::<HalfLen>::default();
            offsets.extend([vec![1, 2, 3, 4]]);
            assert_eq!(offsets.offsets, [0, 2]);

            let panic = catch_unwind(AssertUnwindSafe(|| {
                if fallible {
                    let _result = offsets.try_extend([vec![]]);
                } else {
                    offsets.extend([vec![]]);
                }
            }))
            .expect_err("appending panics");
            assert_eq!(panic.downcast_ref::<&str>(), Some(&"data length decreased"));
            assert_eq!(offsets.offsets, [0, 2]);
        }
    }

    #[test]
    fn try_extend_reports_offset_overflow() {
        // The data reports `i32::MAX` more values than it holds, so the first
        // appended value takes its length past what `i32` offsets can address.
        type Overflowing = Misbehaving<false, { usize::MAX }, 0x7fff_ffff>;
        let mut offsets = Offsets::<Overflowing>::default();
        assert_eq!(
            offsets.try_extend([vec![1]]),
            Err(TryReserveError::CapacityOverflow)
        );
        assert_eq!(offsets.offsets, [0]);
        assert_eq!(offsets.data.0, [0_i32; 0]);
    }

    #[test]
    fn try_extend_rolls_back_on_failure() {
        let mut offsets = Offsets::<Misbehaving<false, 3>>::default();
        offsets.extend([vec![1]]);
        assert_eq!(
            offsets.try_extend([vec![2], vec![3, 4]]),
            Err(TryReserveError::AllocError(core::alloc::AllocError))
        );
        assert_eq!(offsets.offsets, [0, 1]);
        assert_eq!(offsets.data.0, [1]);
    }

    #[test]
    fn offsets_stay_sorted() {
        extern crate std;
        use std::panic::{AssertUnwindSafe, catch_unwind};

        let mut offsets = Offsets::<Vec<i32>>::default();
        let mut state = 0x2545_f491_u32;
        for step in 0..if cfg!(miri) { 12 } else { 200 } {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            let count = usize::try_from((state >> 8) % 5).expect("small count");
            let list = |index: usize| vec![1; index];
            match state % 4 {
                0 => offsets.extend((0..count).map(list)),
                1 => offsets
                    .try_extend((0..count).map(list))
                    .expect("no allocation failure"),
                2 => offsets.truncate(offsets.len().saturating_sub(count)),
                _ => {
                    let lists = (0..=count).map(|index| {
                        assert!(index < count, "interrupt extend");
                        list(index)
                    });
                    let interrupted = catch_unwind(AssertUnwindSafe(|| {
                        if step % 2 == 0 {
                            offsets.extend(lists);
                        } else {
                            offsets.try_extend(lists).expect("no allocation failure");
                        }
                    }));
                    assert!(interrupted.is_err(), "step {step} was not interrupted");
                }
            }
            assert_eq!(offsets.offsets.first(), Some(&0), "step {step}");
            assert!(offsets.offsets.is_sorted(), "step {step}");
        }
    }

    #[test]
    fn clone() {
        let offsets = [vec![1, 2], vec![], vec![3]]
            .into_iter()
            .collect::<Offsets<Vec<i32>>>();
        let cloned = offsets.clone();
        assert_eq!(
            cloned.into_iter_owned().collect::<Vec<_>>(),
            offsets.into_iter_owned().collect::<Vec<_>>()
        );
    }

    #[test]
    fn iter_views_matches_view() {
        let lists = [vec![1, 2], vec![], vec![3, 4, 5], vec![6], vec![]];
        for len in 0..=lists.len() {
            let offsets = lists[..len].iter().cloned().collect::<Offsets<Vec<i32>>>();
            let expected = (0..len)
                .map(|index| offsets.view(index).map(IntoOwned::into_owned))
                .collect::<Option<Vec<Vec<i32>>>>()
                .expect("in bounds");
            assert_eq!(expected, &lists[..len]);

            let iter = offsets.iter_views();
            assert_eq!(iter.len(), len);
            assert_eq!(
                iter.clone().map(IntoOwned::into_owned).collect::<Vec<_>>(),
                expected
            );
            assert_eq!(
                iter.clone()
                    .rev()
                    .map(IntoOwned::into_owned)
                    .collect::<Vec<_>>(),
                expected.iter().rev().cloned().collect::<Vec<_>>()
            );
            for index in 0..=len {
                assert_eq!(
                    offsets.iter_views().nth(index).map(IntoOwned::into_owned),
                    expected.get(index).cloned()
                );
                assert_eq!(
                    offsets
                        .iter_views()
                        .nth_back(index)
                        .map(IntoOwned::into_owned),
                    expected.iter().rev().nth(index).cloned()
                );
            }
        }
    }

    /// Collects the remaining items of `iter` through `next` only.
    fn by_next<I: Iterator>(mut iter: I) -> Vec<I::Item> {
        iter::from_fn(|| iter.next()).collect()
    }

    /// Collects the remaining items of `iter` through `fold`.
    fn by_fold<I: Iterator>(iter: I) -> Vec<I::Item> {
        iter.fold(Vec::new(), |mut items, item| {
            items.push(item);
            items
        })
    }

    #[test]
    fn fold_matches_next() {
        let lists = [vec![1, 2], vec![], vec![3, 4, 5], vec![6], vec![]];
        for len in 0..=lists.len() {
            let offsets = lists[..len].iter().cloned().collect::<Offsets<Vec<i32>>>();
            for skip in 0..=len {
                let mut views = offsets.iter_views();
                views.by_ref().take(skip).for_each(drop);
                assert_eq!(
                    by_fold(views.clone().map(IntoOwned::<Vec<i32>>::into_owned)),
                    by_next(views.map(IntoOwned::<Vec<i32>>::into_owned))
                );

                let mut owned = offsets.clone().into_iter_owned();
                owned.by_ref().take(skip).for_each(drop);
                assert_eq!(by_fold(owned), &lists[skip..len]);
            }
            for item in offsets.iter_views() {
                for skip in 0..=item.len() {
                    let mut values = item.iter_views();
                    values.by_ref().take(skip).for_each(drop);
                    assert_eq!(by_fold(values.clone()), by_next(values));
                }
            }
        }
    }

    #[test]
    fn fold_stops_at_end_of_short_data() {
        let offsets: Offsets<Vec<i32>> = Offsets {
            data: vec![1, 2, 3],
            offsets: vec![0, 2, 5],
            _collection: PhantomData,
        };
        let item = offsets.view(1).expect("a value");
        let values = item.iter_views();
        assert_eq!(by_next(values.clone()), [3]);
        assert_eq!(by_fold(values), [3]);
    }

    #[test]
    fn empty_owned_row_after_child_shrinks() {
        let mut offsets = Offsets::<Vec<i32>>::from_parts(vec![1], vec![0, 1, 1]);
        offsets.data.clear();
        let row = offsets.view(1).expect("empty row");
        assert_eq!(row.into_iter_owned().next(), None);
        assert_eq!(row.into_owned(), []);
    }

    #[test]
    fn owned_rows_reject_missing_values() {
        extern crate std;
        use std::panic::catch_unwind;

        let data = MisreportedLen {
            values: vec![1],
            len: 2,
        };
        let offsets = Offsets::<MisreportedLen>::from_parts(data, vec![0, 2]);
        let row = offsets.view(0).expect("row in bounds");
        assert!(catch_unwind(|| row.into_owned()).is_err());
        assert!(catch_unwind(|| row.into_iter_owned().collect::<Vec<_>>()).is_err());
        assert!(catch_unwind(|| offsets.into_iter_owned().next()).is_err());
    }

    #[test]
    fn into_iter_owned_nth() {
        let lists = [vec![1, 2], vec![], vec![3, 4, 5], vec![6], vec![]];
        let offsets = lists.iter().cloned().collect::<Offsets<Vec<i32>>>();
        for first in 0..=lists.len() {
            for second in 0..=lists.len() {
                let mut expected = lists.iter().cloned();
                let mut iter = offsets.clone().into_iter_owned();
                assert_eq!(iter.nth(first), expected.nth(first));
                assert_eq!(iter.len(), expected.len());
                assert_eq!(iter.nth(second), expected.nth(second));
                assert_eq!(by_next(iter), by_next(expected));
            }
        }
        assert_eq!(offsets.into_iter_owned().nth(usize::MAX), None);
    }

    #[test]
    fn view() {
        let offsets: Offsets<Vec<i32>> = Offsets {
            data: vec![1, 2, 3, 4, 5],
            offsets: vec![0, 2, 3, 4, 5],
            _collection: PhantomData,
        };

        assert_eq!(offsets.len(), 4);

        let slice = offsets.view(0).expect("a value");
        assert_eq!(slice.start, 0);
        assert_eq!(slice.end, 2);
        assert_eq!(slice.view(0), Some(1));
        assert_eq!(slice.view(1), Some(2));
        assert_eq!(slice.view(2), None);
        assert_eq!(slice.view(usize::MAX), None);
        assert_eq!(slice.owned(usize::MAX), None);

        let inner = offsets.view(1).expect("a value");
        assert_eq!(inner.start, 2);
        assert_eq!(inner.view(0), Some(3));
        assert_eq!(inner.view(1), None);
        assert_eq!(inner.view(usize::MAX), None);
        assert_eq!(inner.owned(usize::MAX), None);

        assert!(offsets.view(4).is_none());
        assert!(offsets.view(usize::MAX).is_none());
        assert_eq!(offsets.owned(usize::MAX), None);

        let views = offsets.iter_views().collect::<Vec<_>>();
        assert_eq!(views[0].into_owned(), vec![1, 2]);
        assert_eq!(views[1].into_iter_owned().collect::<Vec<_>>(), vec![3]);
        assert_eq!(views[2].iter_views().collect::<Vec<_>>(), vec![4]);
    }

    fn inner_iter(
        array: &Array<Vec<Vec<i32>>>,
        outer: usize,
        inner: usize,
    ) -> Option<impl DoubleEndedIterator<Item = i32>> {
        Some(array.view(outer)?.view(inner)?.iter_views())
    }

    #[test]
    fn inner_iterator_outlives_view() {
        let array = [vec![vec![1, 2], vec![3]], vec![vec![4, 5, 6]]]
            .into_iter()
            .collect::<Array<Vec<Vec<i32>>>>();
        assert_eq!(
            inner_iter(&array, 0, 0).map(Iterator::collect::<Vec<_>>),
            Some(vec![1, 2])
        );
        assert_eq!(
            inner_iter(&array, 1, 0).map(Iterator::collect::<Vec<_>>),
            Some(vec![4, 5, 6])
        );
        assert!(inner_iter(&array, 0, 2).is_none());
        assert!(inner_iter(&array, 2, 0).is_none());
    }

    #[test]
    fn flat_map_nested() {
        let array = [vec![vec![1, 2], vec![3]], vec![], vec![vec![], vec![4]]]
            .into_iter()
            .collect::<Array<Vec<Vec<i32>>>>();
        assert_eq!(
            array
                .iter_views()
                .flat_map(|outer| outer.iter_views())
                .map(IntoOwned::into_owned)
                .collect::<Vec<_>>(),
            [vec![1, 2], vec![3], vec![], vec![4]]
        );
        assert_eq!(
            array
                .iter_views()
                .flat_map(|outer| outer.iter_views())
                .flat_map(|inner| inner.iter_views())
                .collect::<Vec<_>>(),
            [1, 2, 3, 4]
        );
    }

    #[test]
    fn flat_map_nullable() {
        let array = [vec![Some(1), None], vec![], vec![None, Some(2)]]
            .into_iter()
            .collect::<Array<Vec<Option<i32>>>>();
        assert_eq!(
            array
                .iter_views()
                .flat_map(|row| row.iter_views())
                .collect::<Vec<_>>(),
            [Some(1), None, None, Some(2)]
        );
    }

    #[test]
    fn views_outlive_outer_views() {
        let array = [vec![vec![1, 2], vec![3]], vec![vec![4]]]
            .into_iter()
            .collect::<Array<Vec<Vec<i32>>>>();
        let first = array
            .view(0)
            .and_then(|outer| outer.view(1))
            .expect("in bounds");
        let second = array
            .view(1)
            .and_then(|outer| outer.view(0))
            .expect("in bounds");
        assert_eq!(first.into_owned(), [3]);
        assert_eq!(second.into_owned(), [4]);
        assert_eq!(first.len() + second.len(), 2);
    }

    #[test]
    fn row_copies_delegate_to_the_child() {
        use alloc::rc::Rc;
        use core::cell::RefCell;

        struct Indices(Rc<RefCell<Vec<Range<usize>>>>);

        impl Length for Indices {
            fn len(&self) -> usize {
                7
            }
        }

        impl Collection for Indices {
            type View<'a> = usize;
            type Owned = usize;
            type Iter<'a> = Range<usize>;
            type IntoIter = Range<usize>;

            fn view(&self, index: usize) -> Option<usize> {
                (index < self.len()).then_some(index)
            }

            fn iter_views(&self) -> Self::Iter<'_> {
                0..self.len()
            }

            fn into_iter_owned(self) -> Self::IntoIter {
                0..self.len()
            }

            type OwnedRange<'a> = Range<usize>;

            fn iter_owned_range(&self, range: Range<usize>) -> Self::OwnedRange<'_> {
                assert!(range.start <= range.end && range.end <= self.len());
                self.0.borrow_mut().push(range.clone());
                range
            }
        }

        let copies = Rc::new(RefCell::new(Vec::new()));
        let offsets = Offsets::<Indices>::from_parts(Indices(Rc::clone(&copies)), vec![0, 2, 7, 7]);
        let row = offsets.view(1).expect("row in bounds");
        assert_eq!(row.into_owned(), [2, 3, 4, 5, 6]);
        let mut values: Range<usize> = row.into_iter_owned();
        let mut exhausted = values.clone();
        assert_eq!(values.next(), Some(2));
        assert_eq!(values.next_back(), Some(6));
        assert_eq!(values.collect::<Vec<_>>(), [3, 4, 5]);
        assert_eq!(exhausted.nth(row.len()), None);
        assert_eq!(exhausted.collect::<Vec<_>>(), []);
        assert_eq!(offsets.view(2).expect("empty row").into_owned(), []);
        let mut rows = offsets.into_iter_owned();
        assert_eq!(rows.next(), Some(vec![0, 1]));
        assert_eq!(rows.nth(1), Some(vec![]));
        assert_eq!(copies.take(), [2..7, 2..7, 0..2]);
    }

    #[test]
    fn row_range_is_relative_and_bounded_by_the_row() {
        extern crate std;
        use std::panic::catch_unwind;

        let offsets = Offsets::<Vec<i32>>::from_parts(vec![0, 1, 2, 3, 4], vec![0, 1, 4, 5]);
        let row = offsets.view(1).expect("row in bounds");
        let iter = row.iter_owned_range(1..3);
        assert_eq!(iter.rev().collect::<Vec<_>>(), [3, 2]);
        assert_eq!(row.iter_owned_range(3..3).next(), None);

        for range in [Range { start: 2, end: 1 }, 0..4, 4..4, 0..usize::MAX] {
            assert!(catch_unwind(|| row.iter_owned_range(range)).is_err());
        }
    }

    #[test]
    fn borrowed_rows_convert_views_and_consuming_vectors_move_items() {
        use crate::collection::{
            slice::{SliceOwnedRange, slice_owned},
            view::AsView,
        };

        #[derive(Debug, PartialEq)]
        struct Item(i32);

        impl<'a> AsView<'a> for Item {
            type View = &'a Self;

            fn as_view(&'a self) -> Self::View {
                self
            }

            type SliceOwned = SliceOwnedRange<'a, Self>;

            fn slice_owned(slice: &'a [Self]) -> Self::SliceOwned {
                slice_owned(slice)
            }
        }

        impl IntoOwned<Item> for &Item {
            fn into_owned(self) -> Item {
                Item(self.0.strict_add(1))
            }
        }

        let offsets = Offsets::<Vec<Item>>::from_parts(vec![Item(1), Item(2)], vec![0, 2]);
        let row = offsets.view(0).expect("row in bounds");
        let iter = row.into_iter_owned();
        assert_eq!(iter.clone().collect::<Vec<_>>(), [Item(2), Item(3)]);
        assert_eq!(iter.rev().collect::<Vec<_>>(), [Item(3), Item(2)]);
        assert_eq!(
            offsets.data.into_iter_owned().collect::<Vec<_>>(),
            [Item(1), Item(2)]
        );

        let nullable = [None, Some(Item(3))];
        assert_eq!(
            nullable.iter_owned_range(0..2).collect::<Vec<_>>(),
            [None, Some(Item(4))]
        );
    }

    #[test]
    fn primitive_rows_use_copied_slice_iterators() {
        let array = [vec![1, 2], vec![3]]
            .into_iter()
            .collect::<Array<Vec<u32>>>();
        let row = array.view(0).expect("row in bounds");
        let iter: iter::Copied<slice::Iter<'_, u32>> = row.into_iter_owned();
        assert_eq!(iter.collect::<Vec<_>>(), [1, 2]);
    }

    #[test]
    fn view_owned_iter_remaining_range() {
        fn assert_fused(_: &impl FusedIterator) {}
        let rows = [vec![], vec![1], vec![2, 3], vec![4, 5, 6, 7, 8], vec![]];
        let offsets = rows.iter().cloned().collect::<Offsets<Vec<i32>>>();
        for (row, view) in rows.iter().zip(offsets.iter_views()) {
            let mut expected = row.iter().copied();
            let mut iter = view.into_iter_owned();
            assert_fused(&iter);
            assert_eq!(iter.next(), expected.next());
            assert_eq!(iter.next_back(), expected.next_back());
            assert_eq!(iter.len(), expected.len());
            assert_eq!(iter.size_hint(), expected.size_hint());
            let remaining = expected.collect::<Vec<_>>();
            assert_eq!(iter.clone().collect::<Vec<_>>(), remaining);
            assert_eq!(iter.by_ref().collect::<Vec<_>>(), remaining);
            assert_eq!(iter.next(), None);
            assert_eq!(iter.next_back(), None);
        }
    }

    #[test]
    fn extend_from_temporary_row() {
        let rows = [vec![vec![1]], vec![vec![2], vec![], vec![3]], vec![]];
        let offsets = rows.iter().cloned().collect::<Offsets<Offsets<Vec<i32>>>>();
        let mut values = vec![vec![0]];
        let iter = offsets.view(1).expect("row in bounds").into_iter_owned();
        values.extend(iter);
        values.extend(offsets.view(2).expect("empty row").into_iter_owned());
        assert_eq!(values, [vec![0], vec![2], vec![], vec![3]]);
    }

    #[test]
    fn nullable_view_reverse_and_owned() {
        let rows = [vec![], vec![Some(1), None, Some(2), None], vec![]];
        let array = rows.iter().cloned().collect::<Array<Vec<Option<u32>>>>();
        for (row, view) in rows.iter().zip(array.iter_views()) {
            assert_eq!(
                view.iter_views().rev().collect::<Vec<_>>(),
                row.iter().copied().rev().collect::<Vec<_>>()
            );
            let mut iter = view.into_iter_owned();
            let mut expected = row.iter().copied();
            assert_eq!(iter.next(), expected.next());
            assert_eq!(iter.next_back(), expected.next_back());
            assert_eq!(iter.collect::<Vec<_>>(), expected.collect::<Vec<_>>());
        }
    }
}
