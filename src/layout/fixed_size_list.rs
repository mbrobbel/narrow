use core::{fmt::Debug, ops::Range};

use crate::{
    buffer::{Buffer, BufferRef, EmptyBuffer, VecBuffer},
    collection::{
        Collection, CollectionAllocIn, CollectionRealloc, TryReserveError, flatten::Flatten,
    },
    layout::{ArrayItem, Memory, MemoryLayout},
    length::Length,
    nullability::{NonNullable, Nullability},
};

/// A collection of fixed-length lists.
///
/// Arrow stores a fixed-size list as a flat child array; the width is schema
/// metadata rather than an offset buffer. Encoding `N` in the Rust type keeps
/// that schema fact attached to the memory layout:
///
/// ```text
/// [[a, b], [c, d]] -> child [a, b, c, d] + width 2
/// ```
///
/// Outer nullability composes around the flattened child independently.
///
/// # Examples
///
/// ```
/// use narrow::{collection::Collection, layout::fixed_size_list::FixedSizeList, nullability::Nullable};
///
/// let values = [[1, 2], [3, 4]].into_iter().collect::<FixedSizeList<i32, 2>>();
/// assert_eq!(values.owned(1), Some([3, 4]));
/// let values = [Some([1, 2]), None].into_iter().collect::<FixedSizeList<i32, 2, Nullable>>();
/// assert_eq!(values.owned(1), Some(None));
/// ```
pub struct FixedSizeList<
    T: ArrayItem,
    const N: usize,
    Nulls: Nullability = NonNullable,
    Storage: Buffer = VecBuffer,
>(Nulls::Collection<Flatten<Memory<T, Storage>, N>, Storage>);

impl<T: ArrayItem, const N: usize, Nulls: Nullability, Storage: Buffer> MemoryLayout
    for FixedSizeList<T, N, Nulls, Storage>
{
}

impl<T: ArrayItem, const N: usize, Nulls: Nullability, Storage: Buffer>
    FixedSizeList<T, N, Nulls, Storage>
{
    /// Constructs a [`FixedSizeList`] from its backing collection.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::{collection::Collection, layout::fixed_size_list::FixedSizeList};
    ///
    /// let original = [[1, 2]].into_iter().collect::<FixedSizeList<i32, 2>>();
    /// let restored = FixedSizeList::<i32, 2>::from_buffer(original.into_buffer());
    /// assert_eq!(restored.owned(0), Some([1, 2]));
    /// ```
    #[must_use]
    pub fn from_buffer(buffer: Nulls::Collection<Flatten<Memory<T, Storage>, N>, Storage>) -> Self {
        Self(buffer)
    }

    /// Returns the backing collection of this [`FixedSizeList`].
    ///
    /// This is the inverse of [`FixedSizeList::from_buffer`].
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::{layout::fixed_size_list::FixedSizeList, length::Length};
    ///
    /// let values = [[1, 2]].into_iter().collect::<FixedSizeList<i32, 2>>();
    /// assert_eq!(values.into_buffer().len(), 1);
    /// ```
    #[must_use]
    pub fn into_buffer(self) -> Nulls::Collection<Flatten<Memory<T, Storage>, N>, Storage> {
        self.0
    }
}

impl<T: ArrayItem, const N: usize, Nulls: Nullability, Storage: Buffer> BufferRef
    for FixedSizeList<T, N, Nulls, Storage>
{
    type Buffer = Nulls::Collection<Flatten<Memory<T, Storage>, N>, Storage>;

    fn buffer_ref(&self) -> &Self::Buffer {
        &self.0
    }
}

impl<T: ArrayItem, const N: usize, Nulls: Nullability, Storage: Buffer> Debug
    for FixedSizeList<T, N, Nulls, Storage>
where
    Nulls::Collection<Flatten<Memory<T, Storage>, N>, Storage>: Debug,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("FixedSizeList").field(&self.0).finish()
    }
}

impl<T: ArrayItem, const N: usize, Nulls: Nullability, Storage: Buffer> Copy
    for FixedSizeList<T, N, Nulls, Storage>
where
    Nulls::Collection<Flatten<Memory<T, Storage>, N>, Storage>: Copy,
{
}

impl<T: ArrayItem, const N: usize, Nulls: Nullability, Storage: Buffer> Clone
    for FixedSizeList<T, N, Nulls, Storage>
where
    Nulls::Collection<Flatten<Memory<T, Storage>, N>, Storage>: Clone,
{
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T: ArrayItem, const N: usize, Nulls: Nullability, Storage: EmptyBuffer> Default
    for FixedSizeList<T, N, Nulls, Storage>
where
    Nulls::Collection<Flatten<Memory<T, Storage>, N>, Storage>: Default,
{
    fn default() -> Self {
        Self(Default::default())
    }
}

impl<T: ArrayItem, const N: usize, Nulls: Nullability, Storage: Buffer> Extend<Nulls::Item<[T; N]>>
    for FixedSizeList<T, N, Nulls, Storage>
where
    Nulls::Collection<Flatten<Memory<T, Storage>, N>, Storage>: Extend<Nulls::Item<[T; N]>>,
{
    fn extend<I: IntoIterator<Item = Nulls::Item<[T; N]>>>(&mut self, iter: I) {
        self.0.extend(iter);
    }
}

impl<T: ArrayItem, const N: usize, Nulls: Nullability, Storage: Buffer>
    FromIterator<Nulls::Item<[T; N]>> for FixedSizeList<T, N, Nulls, Storage>
where
    Nulls::Collection<Flatten<Memory<T, Storage>, N>, Storage>: FromIterator<Nulls::Item<[T; N]>>,
{
    fn from_iter<I: IntoIterator<Item = Nulls::Item<[T; N]>>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl<T: ArrayItem, const N: usize, Nulls: Nullability, Storage: Buffer> Length
    for FixedSizeList<T, N, Nulls, Storage>
{
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl<T: ArrayItem, const N: usize, Nulls: Nullability, Storage: Buffer> Collection
    for FixedSizeList<T, N, Nulls, Storage>
{
    type View<'collection>
        = <Nulls::Collection<Flatten<Memory<T, Storage>, N>, Storage> as Collection>::View<
        'collection,
    >
    where
        Self: 'collection;

    type Owned = Nulls::Item<[T; N]>;

    fn view(&self, index: usize) -> Option<Self::View<'_>> {
        self.0.view(index)
    }

    type OwnedRange<'collection>
        = <Nulls::Collection<Flatten<Memory<T, Storage>, N>, Storage> as Collection>::OwnedRange<
        'collection,
    >
    where
        Self: 'collection;

    #[inline]
    fn iter_owned_range(&self, range: Range<usize>) -> Self::OwnedRange<'_> {
        self.0.iter_owned_range(range)
    }

    type Iter<'collection>
        = <Nulls::Collection<Flatten<Memory<T, Storage>, N>, Storage> as Collection>::Iter<
        'collection,
    >
    where
        Self: 'collection;

    fn iter_views(&self) -> Self::Iter<'_> {
        self.0.iter_views()
    }

    type IntoIter =
        <Nulls::Collection<Flatten<Memory<T, Storage>, N>, Storage> as Collection>::IntoIter;

    fn into_iter_owned(self) -> Self::IntoIter {
        self.0.into_iter_owned()
    }
}

impl<T: ArrayItem, const N: usize, Nulls: Nullability, Storage: Buffer> CollectionAllocIn
    for FixedSizeList<T, N, Nulls, Storage>
where
    Nulls::Collection<Flatten<Memory<T, Storage>, N>, Storage>: CollectionAllocIn,
{
    type Alloc =
        <Nulls::Collection<Flatten<Memory<T, Storage>, N>, Storage> as CollectionAllocIn>::Alloc;

    fn with_capacity_in(capacity: usize, alloc: Self::Alloc) -> Self {
        Self(
            Nulls::Collection::<Flatten<Memory<T, Storage>, N>, Storage>::with_capacity_in(
                capacity, alloc,
            ),
        )
    }

    fn from_iter_in<I: IntoIterator<Item = Self::Owned>>(iter: I, alloc: Self::Alloc) -> Self {
        Self(
            Nulls::Collection::<Flatten<Memory<T, Storage>, N>, Storage>::from_iter_in(iter, alloc),
        )
    }

    fn try_with_capacity_in(capacity: usize, alloc: Self::Alloc) -> Result<Self, TryReserveError> {
        Nulls::Collection::<Flatten<Memory<T, Storage>, N>, Storage>::try_with_capacity_in(
            capacity, alloc,
        )
        .map(Self)
    }

    fn try_from_iter_in<I: IntoIterator<Item = Self::Owned>>(
        iter: I,
        alloc: Self::Alloc,
    ) -> Result<Self, TryReserveError> {
        Nulls::Collection::<Flatten<Memory<T, Storage>, N>, Storage>::try_from_iter_in(iter, alloc)
            .map(Self)
    }
}

impl<T: ArrayItem, const N: usize, Nulls: Nullability, Storage: Buffer> CollectionRealloc
    for FixedSizeList<T, N, Nulls, Storage>
where
    Nulls::Collection<Flatten<Memory<T, Storage>, N>, Storage>: CollectionRealloc,
{
    fn allocator(&self) -> Self::Alloc {
        self.0.allocator()
    }

    fn try_reserve(&mut self, additional: usize) -> Result<(), TryReserveError> {
        self.0.try_reserve(additional)
    }

    fn try_extend<I: IntoIterator<Item = Self::Owned>>(
        &mut self,
        iter: I,
    ) -> Result<(), TryReserveError> {
        self.0.try_extend(iter)
    }

    fn reserve(&mut self, additional: usize) {
        self.0.reserve(additional);
    }

    fn truncate(&mut self, len: usize) {
        self.0.truncate(len);
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec;

    use crate::{collection::tests::round_trip, nullability::Nullable};

    use super::*;

    #[test]
    fn from_buffer() {
        let list = [[1, 2], [3, 4]]
            .into_iter()
            .collect::<FixedSizeList<i32, 2>>();
        let restored = FixedSizeList::<i32, 2>::from_buffer(list.into_buffer());
        assert_eq!(restored.len(), 2);
        assert_eq!(restored.owned(0), Some([1, 2]));
        assert_eq!(restored.owned(1), Some([3, 4]));
    }

    #[test]
    fn collection() {
        round_trip::<FixedSizeList<_, _>, _>([[1], [2], [3], [4]]);
        round_trip::<FixedSizeList<_, _, Nullable>, _>([Some([1, 2, 3, 4]), None]);
        round_trip::<FixedSizeList<_, _>, _>([[Some(1)], [None], [Some(3)], [Some(4)]]);
        round_trip::<FixedSizeList<_, _, Nullable>, _>([
            Some([Some(1)]),
            None,
            Some([None]),
            Some([Some(4)]),
        ]);
        round_trip::<FixedSizeList<_, _, Nullable>, _>([
            Some([vec![1, 2], vec![3, 4]]),
            None,
            Some([vec![5, 6, 7], vec![8]]),
        ]);
    }
}
