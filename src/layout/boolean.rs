use core::{fmt::Debug, ops::Range};

use crate::{
    bitmap::Bitmap,
    buffer::{Buffer, BufferRef, BufferStorage, VecBuffer},
    collection::{Collection, CollectionAllocIn, CollectionRealloc, TryReserveError},
    layout::MemoryLayout,
    length::Length,
    nullability::{NonNullable, Nullability, sealed::Same},
};

/// Booleans stored as bits in a [`Bitmap`] with optional validity.
///
/// <https://arrow.apache.org/docs/format/Columnar.html#fixed-size-primitive-layout>
///
/// Arrow represents boolean values as bits rather than one byte per value.
/// Nullable booleans compose two independent bitmaps instead of changing that
/// value representation:
///
/// ```text
/// required: value bits
/// optional: value bits + validity bits
/// ```
///
/// [`BufferStorage`] suffices to wrap, borrow and recover both bitmaps.
/// Reading rows requires a [`Buffer`].
///
/// # Examples
///
/// ```
/// use narrow::{collection::Collection, layout::boolean::Boolean, nullability::Nullable};
///
/// let values = [true, false].into_iter().collect::<Boolean>();
/// assert_eq!(values.owned(1), Some(false));
/// let values = [Some(true), None].into_iter().collect::<Boolean<Nullable>>();
/// assert_eq!(values.owned(1), Some(None));
/// ```
///
/// ```compile_fail,E0277
/// use narrow::{buffer::BufferStorage, collection::Collection,
///              layout::boolean::Boolean, nullability::Nullable};
///
/// fn read<B: BufferStorage>(rows: &Boolean<Nullable, B>) {
///     let _ = Collection::view(rows, 0);
/// }
/// ```
pub struct Boolean<Nulls: Nullability = NonNullable, Storage: BufferStorage = VecBuffer>(
    Nulls::Storage<Bitmap<Storage>, Storage>,
);

impl<Nulls: Nullability, Storage: Buffer> MemoryLayout for Boolean<Nulls, Storage> {}

impl<Nulls: Nullability, Storage: BufferStorage> Boolean<Nulls, Storage> {
    /// Constructs a [`Boolean`] from its backing storage.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::{bitmap::Bitmap, collection::Collection, layout::boolean::Boolean};
    ///
    /// let bitmap = [true, false].into_iter().collect::<Bitmap>();
    /// let values = Boolean::<narrow::nullability::NonNullable>::from_buffer(bitmap);
    /// assert_eq!(values.owned(0), Some(true));
    /// ```
    #[must_use]
    pub fn from_buffer(buffer: Nulls::Storage<Bitmap<Storage>, Storage>) -> Self {
        Self(buffer)
    }

    /// Borrows the backing storage without reading any rows.
    ///
    /// With a readable [`Buffer`], [`BufferRef::buffer_ref`] also
    /// preserves the [`Collection`] bound for generic nullability.
    /// Qualify any extension method of the same name as `MyTrait::as_buffer(&rows)`.
    #[must_use]
    pub fn as_buffer(&self) -> &Nulls::Storage<Bitmap<Storage>, Storage> {
        &self.0
    }

    /// Returns the backing storage of this [`Boolean`].
    ///
    /// This is the inverse of [`Boolean::from_buffer`].
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::{layout::boolean::Boolean, length::Length};
    ///
    /// let bitmap = [true, false].into_iter().collect::<Boolean>().into_buffer();
    /// assert_eq!(bitmap.len(), 2);
    /// ```
    #[must_use]
    pub fn into_buffer(self) -> Nulls::Storage<Bitmap<Storage>, Storage> {
        self.0
    }
}

impl<Nulls: Nullability, Storage: Buffer> Boolean<Nulls, Storage> {
    fn from_collection(values: Nulls::Collection<Bitmap<Storage>, Storage>) -> Self {
        Self::from_buffer(values.into())
    }

    fn collection_mut(&mut self) -> &mut Nulls::Collection<Bitmap<Storage>, Storage> {
        Same::as_collection_mut(&mut self.0)
    }
}

impl<Nulls: Nullability, Storage: Buffer> BufferRef for Boolean<Nulls, Storage> {
    type Buffer = Nulls::Collection<Bitmap<Storage>, Storage>;

    fn buffer_ref(&self) -> &Self::Buffer {
        Same::as_collection(&self.0)
    }
}

impl<Nulls: Nullability, Storage: BufferStorage> Debug for Boolean<Nulls, Storage>
where
    Nulls::Storage<Bitmap<Storage>, Storage>: Debug,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("Boolean").field(&self.0).finish()
    }
}

impl<Nulls: Nullability, Storage: BufferStorage> Copy for Boolean<Nulls, Storage> where
    Nulls::Storage<Bitmap<Storage>, Storage>: Copy
{
}

impl<Nulls: Nullability, Storage: BufferStorage> Clone for Boolean<Nulls, Storage>
where
    Nulls::Storage<Bitmap<Storage>, Storage>: Clone,
{
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<Nulls: Nullability, Storage: Buffer> Default for Boolean<Nulls, Storage>
where
    Nulls::Collection<Bitmap<Storage>, Storage>: Default,
{
    fn default() -> Self {
        Self::from_collection(Default::default())
    }
}

impl<Nulls: Nullability, Storage: BufferStorage> Length for Boolean<Nulls, Storage> {
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl<Nulls: Nullability, Storage: Buffer> FromIterator<Nulls::Item<bool>>
    for Boolean<Nulls, Storage>
where
    Nulls::Collection<Bitmap<Storage>, Storage>: FromIterator<Nulls::Item<bool>>,
{
    fn from_iter<I: IntoIterator<Item = Nulls::Item<bool>>>(iter: I) -> Self {
        Self::from_collection(iter.into_iter().collect())
    }
}

impl<Nulls: Nullability, Storage: Buffer> Extend<Nulls::Item<bool>> for Boolean<Nulls, Storage>
where
    Nulls::Collection<Bitmap<Storage>, Storage>: Extend<Nulls::Item<bool>>,
{
    fn extend<I: IntoIterator<Item = Nulls::Item<bool>>>(&mut self, iter: I) {
        self.collection_mut().extend(iter);
    }
}

impl<Nulls: Nullability, Storage: Buffer> Collection for Boolean<Nulls, Storage> {
    type View<'collection>
        = <Nulls::Collection<Bitmap<Storage>, Storage> as Collection>::View<'collection>
    where
        Self: 'collection;

    type Owned = <Nulls::Collection<Bitmap<Storage>, Storage> as Collection>::Owned;

    fn view(&self, index: usize) -> Option<Self::View<'_>> {
        self.buffer_ref().view(index)
    }

    type OwnedRange<'collection>
        = <Nulls::Collection<Bitmap<Storage>, Storage> as Collection>::OwnedRange<'collection>
    where
        Self: 'collection;

    #[inline]
    fn iter_owned_range(&self, range: Range<usize>) -> Self::OwnedRange<'_> {
        self.buffer_ref().iter_owned_range(range)
    }

    type Iter<'collection>
        = <Nulls::Collection<Bitmap<Storage>, Storage> as Collection>::Iter<'collection>
    where
        Self: 'collection;

    fn iter_views(&self) -> Self::Iter<'_> {
        self.buffer_ref().iter_views()
    }

    type IntoIter = <Nulls::Collection<Bitmap<Storage>, Storage> as Collection>::IntoIter;

    fn into_iter_owned(self) -> Self::IntoIter {
        <Self as BufferRef>::Buffer::from(self.0).into_iter_owned()
    }
}

impl<Nulls: Nullability, Storage: Buffer> CollectionAllocIn for Boolean<Nulls, Storage>
where
    Nulls::Collection<Bitmap<Storage>, Storage>: CollectionAllocIn,
{
    type Alloc = <Nulls::Collection<Bitmap<Storage>, Storage> as CollectionAllocIn>::Alloc;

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

impl<Nulls: Nullability, Storage: Buffer> CollectionRealloc for Boolean<Nulls, Storage>
where
    Nulls::Collection<Bitmap<Storage>, Storage>: CollectionRealloc,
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
    use crate::{collection::tests::round_trip, nullability::Nullable};

    use super::*;

    #[test]
    fn from_buffer() {
        let boolean = [true, false, true, true]
            .into_iter()
            .collect::<Boolean<NonNullable>>();
        let restored = Boolean::<NonNullable>::from_buffer(boolean.into_buffer());
        assert_eq!(restored.len(), 4);
        assert_eq!(restored.owned(0), Some(true));
        assert_eq!(restored.owned(1), Some(false));
    }

    #[test]
    fn collection() {
        round_trip::<Boolean, _>([true, false, true, true]);
        round_trip::<Boolean<Nullable>, _>([Some(true), None, Some(false), Some(true)]);
    }
}
