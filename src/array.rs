//! Sequences of values with known length all having the same type.

use core::{fmt::Debug, ops::Range};

use crate::{
    buffer::{Buffer, BufferRef, EmptyBuffer, VecBuffer},
    collection::{Collection, CollectionAllocIn, CollectionRealloc, TryReserveError},
    layout::ArrayItem,
    length::Length,
};

/// An array of items `T`, stored using their [`ArrayItem`] memory.
///
/// `Array` is the logical facade over Arrow's physical layouts. Users name the
/// item type, and [`ArrayItem`] recursively selects the buffers encoded by that
/// type:
///
/// ```text
/// Array<Option<Vec<i32>>>
///     -> nullable variable-size list
///     -> validity + offsets + contiguous i32 values
/// ```
///
/// The wrapper delegates collection behavior to that selected memory layout.
/// An array implements [`Copy`] whenever its physical layout does. Copying
/// borrowed storage copies the slice references and metadata. Copying inline
/// storage also copies the values.
///
/// # Examples
///
/// ```
/// use narrow::{array::Array, collection::Collection};
///
/// let values = [Some(1), None].into_iter().collect::<Array<Option<i32>>>();
/// assert_eq!(values.owned(0), Some(Some(1)));
/// assert_eq!(values.owned(1), Some(None));
/// ```
///
/// A borrowed list can be copied even though its owned rows are vectors.
///
/// ```
/// use narrow::{array::Array, buffer::SliceBuffer};
///
/// type Lists<'a> = Array<Option<Vec<Option<i32>>>, SliceBuffer<'a>>;
///
/// fn duplicate<'a>(lists: Lists<'a>) -> (Lists<'a>, Lists<'a>) {
///     (lists, lists)
/// }
/// ```
///
/// An array that owns a vector of values requires an explicit clone.
///
/// ```compile_fail,E0277
/// use narrow::array::Array;
///
/// fn assert_copy<T: Copy>() {}
/// assert_copy::<Array<i32>>();
/// ```
pub struct Array<T: ArrayItem, Storage: Buffer = VecBuffer>(T::Memory<Storage>);

impl<T: ArrayItem, Storage: Buffer> Array<T, Storage> {
    /// Constructs an [`Array`] from its backing memory layout.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::{array::Array, length::Length};
    ///
    /// let original = [1, 2].into_iter().collect::<Array<i32>>();
    /// let restored = Array::<i32>::from_buffer(original.into_buffer());
    /// assert_eq!(restored.len(), 2);
    /// ```
    #[must_use]
    pub fn from_buffer(memory: T::Memory<Storage>) -> Self {
        Self(memory)
    }

    /// Returns the backing memory layout of this [`Array`].
    ///
    /// This is the inverse of [`Array::from_buffer`].
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::{array::Array, length::Length};
    ///
    /// let memory = [1, 2].into_iter().collect::<Array<i32>>().into_buffer();
    /// assert_eq!(memory.len(), 2);
    /// ```
    #[must_use]
    pub fn into_buffer(self) -> T::Memory<Storage> {
        self.0
    }
}

impl<T: ArrayItem, Storage: Buffer> BufferRef for Array<T, Storage> {
    type Buffer = T::Memory<Storage>;

    fn buffer_ref(&self) -> &Self::Buffer {
        &self.0
    }
}

impl<T: ArrayItem, Storage: Buffer> Copy for Array<T, Storage> where T::Memory<Storage>: Copy {}

impl<T: ArrayItem, Storage: Buffer> Clone for Array<T, Storage>
where
    T::Memory<Storage>: Clone,
{
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T: ArrayItem, Storage: Buffer> Debug for Array<T, Storage>
where
    T::Memory<Storage>: Debug,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("Array").field(&self.0).finish()
    }
}

impl<T: ArrayItem, Storage: EmptyBuffer> Default for Array<T, Storage>
where
    T::Memory<Storage>: Default,
{
    fn default() -> Self {
        Self(Default::default())
    }
}

impl<T: ArrayItem, U, Storage: Buffer> Extend<U> for Array<T, Storage>
where
    T::Memory<Storage>: Extend<U>,
{
    fn extend<I: IntoIterator<Item = U>>(&mut self, iter: I) {
        self.0.extend(iter);
    }
}

impl<T: ArrayItem, Storage: Buffer> Length for Array<T, Storage> {
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl<T: ArrayItem, U, Storage: Buffer> FromIterator<U> for Array<T, Storage>
where
    T::Memory<Storage>: FromIterator<U>,
{
    fn from_iter<I: IntoIterator<Item = U>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl<T: ArrayItem, Storage: Buffer> Collection for Array<T, Storage> {
    type View<'collection>
        = <T::Memory<Storage> as Collection>::View<'collection>
    where
        Self: 'collection;

    type Owned = T;

    fn view(&self, index: usize) -> Option<Self::View<'_>> {
        self.0.view(index)
    }

    type OwnedRange<'collection>
        = <T::Memory<Storage> as Collection>::OwnedRange<'collection>
    where
        Self: 'collection;

    #[inline]
    fn iter_owned_range(&self, range: Range<usize>) -> Self::OwnedRange<'_> {
        self.0.iter_owned_range(range)
    }

    type Iter<'collection>
        = <T::Memory<Storage> as Collection>::Iter<'collection>
    where
        Self: 'collection;

    fn iter_views(&self) -> Self::Iter<'_> {
        self.0.iter_views()
    }

    type IntoIter = <T::Memory<Storage> as Collection>::IntoIter;

    fn into_iter_owned(self) -> Self::IntoIter {
        self.0.into_iter_owned()
    }
}

impl<T: ArrayItem, Storage: Buffer> CollectionAllocIn for Array<T, Storage>
where
    T::Memory<Storage>: CollectionAllocIn,
{
    type Alloc = <T::Memory<Storage> as CollectionAllocIn>::Alloc;

    fn with_capacity_in(capacity: usize, alloc: Self::Alloc) -> Self {
        Self(T::Memory::<Storage>::with_capacity_in(capacity, alloc))
    }

    fn from_iter_in<I: IntoIterator<Item = Self::Owned>>(iter: I, alloc: Self::Alloc) -> Self {
        Self(T::Memory::<Storage>::from_iter_in(iter, alloc))
    }

    fn try_with_capacity_in(capacity: usize, alloc: Self::Alloc) -> Result<Self, TryReserveError> {
        T::Memory::<Storage>::try_with_capacity_in(capacity, alloc).map(Self)
    }

    fn try_from_iter_in<I: IntoIterator<Item = Self::Owned>>(
        iter: I,
        alloc: Self::Alloc,
    ) -> Result<Self, TryReserveError> {
        T::Memory::<Storage>::try_from_iter_in(iter, alloc).map(Self)
    }
}

impl<T: ArrayItem, Storage: Buffer> CollectionRealloc for Array<T, Storage>
where
    T::Memory<Storage>: CollectionRealloc,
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

    use alloc::{alloc::Global, vec, vec::Vec};

    use crate::{
        buffer::{ArcBuffer, ArrayBuffer, BoxBuffer, RcBuffer, SliceBuffer},
        collection::tests::round_trip,
        fixed_size::FixedSizeArray,
        layout::fixed_size_primitive::FixedSizePrimitive,
        validity::Validity,
    };

    use super::*;

    #[test]
    fn copy_follows_physical_storage() {
        #[derive(Default)]
        struct Inline;
        impl Buffer for Inline {
            type Alloc = ();
            type For<T: crate::fixed_size::FixedSize> = [T; 2];
        }

        fn assert_copy<T: Copy>() {}

        let values = [1, 2];
        let data = Validity::from_collection(values.as_slice());
        let array = Array::<Option<i32>, SliceBuffer<'_>>::from_buffer(
            FixedSizePrimitive::from_buffer(data),
        );
        let copied = array;
        assert_eq!(array.view(0), Some(Some(1)));
        assert_eq!(copied.view(1), Some(Some(2)));

        assert_copy::<Array<Option<[Option<bool>; 2]>, ArrayBuffer<8>>>();
        assert_copy::<Array<Option<Vec<Option<bool>>>, Inline>>();
        assert_copy::<Array<()>>();
    }

    #[test]
    fn clone() {
        fn clones<T: ArrayItem<Memory<VecBuffer>: Clone> + Clone + Debug + PartialEq>(items: &[T])
        where
            Array<T>: FromIterator<T> + Collection<Owned = T>,
        {
            let array = items.iter().cloned().collect::<Array<T>>();
            assert_eq!(array.clone().into_iter_owned().collect::<Vec<_>>(), *items);
        }
        clones(&[1, 2, 3]);
        clones(&[Some(1), None, Some(3)]);
        clones(&[true, false]);
        clones(&[Some(true), None]);
        clones(&[[1, 2], [3, 4]]);
        clones(&[Some([1, 2]), None]);
        clones(&[vec![1, 2], vec![], vec![3]]);
        clones(&[Some(vec![1, 2]), None]);
    }

    #[test]
    fn from_buffer() {
        let array = [1, 2, 3, 4].into_iter().collect::<Array<i32>>();
        let restored = Array::<i32>::from_buffer(array.into_buffer());
        assert_eq!(restored.len(), 4);
        assert_eq!(restored.owned(0), Some(1));
        assert_eq!(restored.owned(3), Some(4));
    }

    #[test]
    fn alloc_in_nested() {
        type Nested = Array<Option<alloc::vec::Vec<i32>>>;

        let infallible =
            <Nested as CollectionAllocIn>::from_iter_in([Some(alloc::vec![1, 2]), None], Global);
        assert_eq!(infallible.owned(0), Some(Some(alloc::vec![1, 2])));
        assert_eq!(infallible.owned(1), Some(None));

        let mut array = <Nested as CollectionAllocIn>::try_from_iter_in(
            [Some(alloc::vec![1, 2]), None],
            Global,
        )
        .expect("allocation succeeds");
        assert_eq!(array.owned(0), Some(Some(alloc::vec![1, 2])));
        assert_eq!(array.owned(1), Some(None));
        array
            .try_extend([Some(alloc::vec![3, 4, 5])])
            .expect("allocation succeeds");
        assert_eq!(array.owned(2), Some(Some(alloc::vec![3, 4, 5])));
    }

    #[test]
    fn from_iter_with_loose_size_hint() {
        fn from_iter<T: ArrayItem + Clone + Debug + PartialEq>(items: &[T])
        where
            Array<T>: FromIterator<T> + CollectionAllocIn<Alloc = Global> + Collection<Owned = T>,
        {
            // Reports a size hint of `(0, Some(usize::MAX))`.
            let iter = || (0..usize::MAX).map_while(|index| items.get(index).cloned());
            assert_eq!(iter().size_hint(), (0, Some(usize::MAX)));

            let collected = iter().collect::<Array<T>>();
            assert_eq!(collected.into_iter_owned().collect::<Vec<_>>(), items);

            let infallible = Array::<T>::from_iter_in(iter(), Global);
            assert_eq!(infallible.into_iter_owned().collect::<Vec<_>>(), items);

            let fallible =
                Array::<T>::try_from_iter_in(iter(), Global).expect("allocation succeeds");
            assert_eq!(fallible.into_iter_owned().collect::<Vec<_>>(), items);
        }
        from_iter(&[Some(1), None, Some(3)]);
        from_iter(&[Some(true), None, Some(false)]);
        from_iter(&[vec![1, 2], vec![], vec![3]]);
        from_iter(&[Some(vec![1, 2]), None, Some(vec![3])]);
    }

    #[test]
    fn extend_forwards_backing_input_type() {
        fn extend<T: ArrayItem, U, Storage: Buffer, I: IntoIterator<Item = U>>(
            array: &mut Array<T, Storage>,
            iter: I,
        ) where
            T::Memory<Storage>: Extend<U>,
        {
            array.extend(iter);
        }

        let mut array = Array::<i32>::default();
        extend(&mut array, [1, 2, 3, 4]);
        assert_eq!(
            array.into_iter_owned().collect::<alloc::vec::Vec<_>>(),
            [1, 2, 3, 4]
        );
    }

    #[test]
    fn default_is_empty() {
        fn empty<T: ArrayItem, Storage: Buffer>()
        where
            Array<T, Storage>: Default,
        {
            let array = Array::<T, Storage>::default();
            assert!(array.is_empty());
            assert_eq!(array.into_iter_owned().count(), 0);
        }
        fn storage<Storage: EmptyBuffer>()
        where
            Array<(), Storage>: Default,
            Array<bool, Storage>: Default,
            Array<Option<bool>, Storage>: Default,
            Array<i32, Storage>: Default,
            Array<Option<i32>, Storage>: Default,
            Array<[i32; 2], Storage>: Default,
            Array<Option<[i32; 2]>, Storage>: Default,
        {
            empty::<(), Storage>();
            empty::<bool, Storage>();
            empty::<Option<bool>, Storage>();
            empty::<i32, Storage>();
            empty::<Option<i32>, Storage>();
            empty::<[i32; 2], Storage>();
            empty::<Option<[i32; 2]>, Storage>();
        }
        storage::<VecBuffer>();
        storage::<BoxBuffer>();
        storage::<RcBuffer>();
        storage::<ArcBuffer>();
        storage::<SliceBuffer<'_>>();
        empty::<Vec<i32>, VecBuffer>();
        empty::<Option<Vec<i32>>, VecBuffer>();
    }

    #[test]
    fn collection() {
        // Boolean
        round_trip::<Array<_>, _>([true, false, true, true]);
        round_trip::<Array<_>, _>([Some(true), None, Some(false), Some(true)]);

        // Fixed size primitive
        round_trip::<Array<_>, _>([1, 2, 3, 4]);
        round_trip::<Array<_>, _>([Some(1), None, Some(3), Some(4)]);
        round_trip::<Array<FixedSizeArray<u8, 4>>, _>([[1, 2, 3, 4].into(), [5, 6, 7, 8].into()]);
        round_trip::<Array<Option<FixedSizeArray<u8, 4>>>, _>([Some([1, 2, 3, 4].into()), None]);

        // Fixed size list
        round_trip::<Array<_>, _>([[1, 2, 3, 4], [5, 6, 7, 8]]);
        round_trip::<Array<_>, _>([Some([1, 2, 3, 4]), None]);
        round_trip::<Array<_>, _>([Some([Some(1), None, Some(3), Some(4)]), None]);
        round_trip::<Array<_>, _>([
            Some([Some(vec![1, 2]), None, Some(vec![3]), Some(vec![4])]),
            None,
            Some([None, Some(vec![5, 6, 7, 8]), None, None]),
        ]);

        // Variable size binary
        round_trip::<Array<_>, _>([vec![1_u8, 2, 3, 4], vec![5, 6, 7, 8]]);
        round_trip::<Array<_>, _>([Some(vec![1_u8, 2, 3, 4]), None]);

        // Variable size list
        round_trip::<Array<_>, _>([vec![1, 2, 3, 4], vec![5, 6, 7, 8]]);
        round_trip::<Array<_>, _>([Some(vec![1, 2, 3, 4]), None]);
        round_trip::<Array<_>, _>([vec![vec![1, 2], vec![3, 4]], vec![vec![5, 6, 7], vec![8]]]);
        round_trip::<Array<_>, _>([Some(vec![Some(1), None, Some(3), Some(4)]), None]);
        round_trip::<Array<_>, _>([
            Some(vec![
                Some(vec![1, 2]),
                None,
                Some(vec![3, 4, 5, 6]),
                Some(vec![7, 8]),
            ]),
            None,
            Some(vec![None]),
            Some(vec![Some(vec![])]),
            None,
        ]);
        round_trip::<Array<_>, _>([vec![[1, 2], [3, 4]], vec![[5, 6], [7, 8]]]);
        round_trip::<Array<_>, _>([vec![Some([1, 2]), None], vec![None, Some([7, 8])]]);
        round_trip::<Array<_>, _>([Some(vec![Some([1, 2]), None]), None]);
    }
}
