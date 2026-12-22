use core::{fmt::Debug, ops::Range};

use crate::{
    buffer::{Buffer, BufferRef, BufferStorage, EmptyBuffer, VecBuffer},
    collection::{Collection, CollectionAllocIn, CollectionRealloc, TryReserveError},
    fixed_size::FixedSize,
    layout::MemoryLayout,
    length::Length,
    nullability::{NonNullable, Nullability, sealed::Same},
};

/// A contiguous buffer of [`FixedSize`] items with optional validity.
///
/// <https://arrow.apache.org/docs/format/Columnar.html#fixed-size-primitive-layout>
///
/// Fixed-width Arrow values map directly to one contiguous typed buffer.
/// Nullability wraps that buffer with validity metadata while leaving the
/// value bytes and scalar type unchanged.
///
/// [`BufferStorage`] suffices to wrap, borrow and recover the backing
/// storage. Reading rows requires a [`Buffer`]. Use `B: Buffer` alone
/// for readable buffers so Rust can identify the two `B::For<T>` types.
///
/// # Examples
///
/// ```
/// use narrow::{collection::Collection, layout::fixed_size_primitive::FixedSizePrimitive, nullability::Nullable};
///
/// let values = [1, 2].into_iter().collect::<FixedSizePrimitive<i32>>();
/// assert_eq!(values.owned(1), Some(2));
/// let values = [Some(1), None].into_iter().collect::<FixedSizePrimitive<i32, Nullable>>();
/// assert_eq!(values.owned(1), Some(None));
/// ```
///
/// The same constructor works with owned buffers and borrowed slices.
///
/// ```
/// use narrow::{
///     buffer::{BufferStorage, SliceBuffer}, collection::Collection,
///     layout::fixed_size_primitive::FixedSizePrimitive, nullability::Nullable,
///     validity::Validity,
/// };
///
/// fn all_valid<B: BufferStorage>(values: B::For<i32>) -> FixedSizePrimitive<i32, Nullable, B> {
///     FixedSizePrimitive::from_buffer(Validity::from_collection(values))
/// }
///
/// let rows = all_valid::<SliceBuffer>(&[3, 5]);
/// assert!(rows.as_buffer().as_parts().1.is_none());
/// assert_eq!(rows.view(1), Some(Some(5)));
/// ```
///
/// ```compile_fail,E0277
/// use narrow::{buffer::BufferStorage, collection::Collection,
///              layout::fixed_size_primitive::FixedSizePrimitive, nullability::NonNullable};
///
/// fn read<B: BufferStorage>(rows: &FixedSizePrimitive<i32, NonNullable, B>) {
///     let _ = Collection::view(rows, 0);
/// }
/// ```
pub struct FixedSizePrimitive<
    T: FixedSize,
    Nulls: Nullability = NonNullable,
    Storage: BufferStorage = VecBuffer,
>(Nulls::Storage<Storage::For<T>, Storage>);

impl<T: FixedSize, Nulls: Nullability, Storage: Buffer> MemoryLayout
    for FixedSizePrimitive<T, Nulls, Storage>
{
}

impl<T: FixedSize, Nulls: Nullability, Storage: BufferStorage>
    FixedSizePrimitive<T, Nulls, Storage>
{
    /// Constructs a [`FixedSizePrimitive`] from its backing storage.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::{collection::Collection, layout::fixed_size_primitive::FixedSizePrimitive};
    ///
    /// let values = FixedSizePrimitive::<i32>::from_buffer(vec![1, 2]);
    /// assert_eq!(values.owned(0), Some(1));
    /// ```
    #[must_use]
    pub fn from_buffer(buffer: Nulls::Storage<Storage::For<T>, Storage>) -> Self {
        Self(buffer)
    }

    /// Borrows the backing storage without reading any rows.
    ///
    /// With a readable [`Buffer`], [`BufferRef::buffer_ref`] also
    /// preserves the [`Collection`] bound for generic nullability.
    /// Qualify any extension method of the same name as `MyTrait::as_buffer(&rows)`.
    #[must_use]
    pub fn as_buffer(&self) -> &Nulls::Storage<Storage::For<T>, Storage> {
        &self.0
    }

    /// Borrows the entire backing storage exclusively.
    ///
    /// For nullable rows this borrows the [`Validity`](crate::validity::Validity)
    /// wrapper, keeping the values and bitmap together.
    ///
    /// ```
    /// use narrow::{collection::Collection, layout::fixed_size_primitive::FixedSizePrimitive};
    ///
    /// let mut rows = FixedSizePrimitive::<i32>::from_buffer(vec![1, 2]);
    /// rows.as_buffer_mut()[0] = 3;
    /// assert_eq!(rows.view(0), Some(3));
    /// ```
    pub fn as_buffer_mut(&mut self) -> &mut Nulls::Storage<Storage::For<T>, Storage> {
        &mut self.0
    }

    /// Returns the backing storage of this [`FixedSizePrimitive`].
    ///
    /// This is the inverse of [`FixedSizePrimitive::from_buffer`].
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::layout::fixed_size_primitive::FixedSizePrimitive;
    ///
    /// let values = [1, 2].into_iter().collect::<FixedSizePrimitive<i32>>();
    /// assert_eq!(values.into_buffer(), [1, 2]);
    /// ```
    #[must_use]
    pub fn into_buffer(self) -> Nulls::Storage<Storage::For<T>, Storage> {
        self.0
    }
}

impl<T: FixedSize, Nulls: Nullability, Storage: Buffer> FixedSizePrimitive<T, Nulls, Storage> {
    fn from_collection(values: Nulls::Collection<Storage::For<T>, Storage>) -> Self {
        Self::from_buffer(values.into())
    }

    fn collection_mut(&mut self) -> &mut Nulls::Collection<Storage::For<T>, Storage> {
        Same::as_collection_mut(&mut self.0)
    }
}

impl<T: FixedSize, Nulls: Nullability, Storage: Buffer> BufferRef
    for FixedSizePrimitive<T, Nulls, Storage>
{
    type Buffer = Nulls::Collection<Storage::For<T>, Storage>;

    fn buffer_ref(&self) -> &Self::Buffer {
        Same::as_collection(&self.0)
    }
}

impl<T: FixedSize, Nulls: Nullability, Storage: BufferStorage> Debug
    for FixedSizePrimitive<T, Nulls, Storage>
where
    Nulls::Storage<Storage::For<T>, Storage>: Debug,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("FixedSizePrimitive").field(&self.0).finish()
    }
}

impl<T: FixedSize, Nulls: Nullability, Storage: BufferStorage> Copy
    for FixedSizePrimitive<T, Nulls, Storage>
where
    Nulls::Storage<Storage::For<T>, Storage>: Copy,
{
}

impl<T: FixedSize, Nulls: Nullability, Storage: BufferStorage> Clone
    for FixedSizePrimitive<T, Nulls, Storage>
where
    Nulls::Storage<Storage::For<T>, Storage>: Clone,
{
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T: FixedSize, Nulls: Nullability, Storage: EmptyBuffer> Default
    for FixedSizePrimitive<T, Nulls, Storage>
where
    Nulls::Collection<Storage::For<T>, Storage>: Default,
{
    fn default() -> Self {
        Self::from_collection(Default::default())
    }
}

impl<T: FixedSize, Nulls: Nullability, Storage: BufferStorage> Length
    for FixedSizePrimitive<T, Nulls, Storage>
{
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl<T: FixedSize, Nulls: Nullability, Storage: Buffer> FromIterator<Nulls::Item<T>>
    for FixedSizePrimitive<T, Nulls, Storage>
where
    Nulls::Collection<Storage::For<T>, Storage>: FromIterator<Nulls::Item<T>>,
{
    fn from_iter<I: IntoIterator<Item = Nulls::Item<T>>>(iter: I) -> Self {
        Self::from_collection(iter.into_iter().collect())
    }
}

impl<T: FixedSize, Nulls: Nullability, Storage: Buffer> Extend<Nulls::Item<T>>
    for FixedSizePrimitive<T, Nulls, Storage>
where
    Nulls::Collection<Storage::For<T>, Storage>: Extend<Nulls::Item<T>>,
{
    fn extend<I: IntoIterator<Item = Nulls::Item<T>>>(&mut self, iter: I) {
        self.collection_mut().extend(iter);
    }
}

impl<T: FixedSize, Nulls: Nullability, Storage: Buffer> Collection
    for FixedSizePrimitive<T, Nulls, Storage>
{
    type View<'collection>
        = <Nulls::Collection<Storage::For<T>, Storage> as Collection>::View<'collection>
    where
        Self: 'collection;

    type Owned = <Nulls::Collection<Storage::For<T>, Storage> as Collection>::Owned;

    fn view(&self, index: usize) -> Option<Self::View<'_>> {
        self.buffer_ref().view(index)
    }

    type OwnedRange<'collection>
        = <Nulls::Collection<Storage::For<T>, Storage> as Collection>::OwnedRange<'collection>
    where
        Self: 'collection;

    #[inline]
    fn iter_owned_range(&self, range: Range<usize>) -> Self::OwnedRange<'_> {
        self.buffer_ref().iter_owned_range(range)
    }

    type Iter<'collection>
        = <Nulls::Collection<Storage::For<T>, Storage> as Collection>::Iter<'collection>
    where
        Self: 'collection;

    fn iter_views(&self) -> Self::Iter<'_> {
        self.buffer_ref().iter_views()
    }

    type IntoIter = <Nulls::Collection<Storage::For<T>, Storage> as Collection>::IntoIter;

    fn into_iter_owned(self) -> Self::IntoIter {
        <Self as BufferRef>::Buffer::from(self.0).into_iter_owned()
    }
}

impl<T: FixedSize, Nulls: Nullability, Storage: Buffer> CollectionAllocIn
    for FixedSizePrimitive<T, Nulls, Storage>
where
    Nulls::Collection<Storage::For<T>, Storage>: CollectionAllocIn,
{
    type Alloc = <Nulls::Collection<Storage::For<T>, Storage> as CollectionAllocIn>::Alloc;

    fn with_capacity_in(capacity: usize, alloc: Self::Alloc) -> Self {
        Self::from_collection(Nulls::Collection::with_capacity_in(capacity, alloc))
    }

    fn from_iter_in<I: IntoIterator<Item = Self::Owned>>(iter: I, alloc: Self::Alloc) -> Self {
        Self::from_collection(Nulls::Collection::from_iter_in(iter, alloc))
    }

    fn try_with_capacity_in(capacity: usize, alloc: Self::Alloc) -> Result<Self, TryReserveError> {
        Nulls::Collection::try_with_capacity_in(capacity, alloc).map(Self::from_collection)
    }

    fn try_from_iter_in<I: IntoIterator<Item = Self::Owned>>(
        iter: I,
        alloc: Self::Alloc,
    ) -> Result<Self, TryReserveError> {
        Nulls::Collection::try_from_iter_in(iter, alloc).map(Self::from_collection)
    }
}

impl<T: FixedSize, Nulls: Nullability, Storage: Buffer> CollectionRealloc
    for FixedSizePrimitive<T, Nulls, Storage>
where
    Nulls::Collection<Storage::For<T>, Storage>: CollectionRealloc,
{
    fn allocator(&self) -> Self::Alloc {
        self.buffer_ref().allocator()
    }

    fn try_reserve(&mut self, additional: usize) -> Result<(), TryReserveError> {
        self.collection_mut().try_reserve(additional)
    }

    fn try_extend<I: IntoIterator<Item = Self::Owned>>(
        &mut self,
        iter: I,
    ) -> Result<(), TryReserveError> {
        self.collection_mut().try_extend(iter)
    }

    fn reserve(&mut self, additional: usize) {
        self.collection_mut().reserve(additional);
    }

    fn truncate(&mut self, len: usize) {
        self.collection_mut().truncate(len);
    }
}

#[cfg(test)]
mod tests {
    use crate::{collection::tests::round_trip, fixed_size::FixedSizeArray, nullability::Nullable};

    use super::*;

    #[test]
    fn from_buffer() {
        let primitive = [1, 2, 3, 4]
            .into_iter()
            .collect::<FixedSizePrimitive<i32>>();
        let restored = FixedSizePrimitive::<i32>::from_buffer(primitive.into_buffer());
        assert_eq!(restored.len(), 4);
        assert_eq!(restored.owned(0), Some(1));
        assert_eq!(restored.owned(3), Some(4));
    }

    #[test]
    fn collection() {
        round_trip::<FixedSizePrimitive<_>, _>([1, 2, 3, 4]);
        round_trip::<FixedSizePrimitive<_, Nullable>, _>([Some(1), None, Some(3), Some(4)]);
        round_trip::<FixedSizePrimitive<FixedSizeArray<_, _>>, _>([
            [1, 2, 3, 4].into(),
            [5, 6, 7, 8].into(),
        ]);
        round_trip::<FixedSizePrimitive<FixedSizeArray<_, _>, Nullable>, _>([
            Some([1, 2, 3, 4].into()),
            None,
        ]);
    }
}
