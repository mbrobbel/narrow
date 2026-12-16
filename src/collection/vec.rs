extern crate alloc;

use crate::collection::slice::SliceViews;
use alloc::vec::Vec;
use core::{
    alloc::{AllocError, Allocator, Layout},
    ops::Range,
};

use crate::collection::{
    Collection, CollectionAllocIn, CollectionRealloc, TryReserveError, view::AsView,
};

impl<T: for<'any> AsView<'any>, A: Allocator> Collection for Vec<T, A> {
    type View<'collection>
        = <T as AsView<'collection>>::View
    where
        Self: 'collection;

    type Owned = T;

    fn view(&self, index: usize) -> Option<Self::View<'_>> {
        self.get(index).map(AsView::as_view)
    }

    type OwnedRange<'collection>
        = <T as AsView<'collection>>::SliceOwned
    where
        Self: 'collection;

    #[inline]
    fn iter_owned_range(&self, range: Range<usize>) -> Self::OwnedRange<'_> {
        T::slice_owned(&self[range])
    }

    type Iter<'collection>
        = SliceViews<'collection, T>
    where
        Self: 'collection;

    fn iter_views(&self) -> Self::Iter<'_> {
        SliceViews::new(self)
    }

    type IntoIter = <Self as IntoIterator>::IntoIter;

    fn into_iter_owned(self) -> Self::IntoIter {
        <Self as IntoIterator>::into_iter(self)
    }
}

impl<T: for<'any> AsView<'any>, A: Allocator + Clone> CollectionAllocIn for Vec<T, A> {
    type Alloc = A;

    fn with_capacity_in(capacity: usize, alloc: Self::Alloc) -> Self {
        Vec::with_capacity_in(capacity, alloc)
    }

    fn from_iter_in<I: IntoIterator<Item = Self::Owned>>(iter: I, alloc: Self::Alloc) -> Self {
        let items = iter.into_iter();
        let (capacity, _) = items.size_hint();
        let mut collection = Vec::with_capacity_in(capacity, alloc);
        collection.extend(items);
        collection
    }

    fn try_with_capacity_in(capacity: usize, alloc: Self::Alloc) -> Result<Self, TryReserveError> {
        let mut collection = Vec::new_in(alloc);
        try_reserve_exact(&mut collection, capacity)?;
        Ok(collection)
    }

    fn try_from_iter_in<I: IntoIterator<Item = Self::Owned>>(
        iter: I,
        alloc: Self::Alloc,
    ) -> Result<Self, TryReserveError> {
        let mut items = iter.into_iter();
        let (capacity, _) = items.size_hint();
        let mut collection = <Self as CollectionAllocIn>::try_with_capacity_in(capacity, alloc)?;
        let remaining = items.by_ref();
        while let Some(item) = fill_spare_capacity(&mut collection, remaining) {
            try_reserve(&mut collection, 1)?;
            collection.push(item);
        }
        Ok(collection)
    }
}

/// Fills spare capacity and returns the first item that needs more space.
#[inline]
fn fill_spare_capacity<T, A: Allocator>(
    values: &mut Vec<T, A>,
    items: &mut impl Iterator<Item = T>,
) -> Option<T> {
    while values.len() < values.capacity() {
        values.push(items.next()?);
    }
    items.next()
}

/// Reserves room for at least `additional` more items in `values`.
///
/// # Errors
///
/// Returns [`TryReserveError::CapacityOverflow`] when the capacity would
/// exceed `usize::MAX` items or `isize::MAX` bytes, and
/// [`TryReserveError::AllocError`] when the allocator fails.
pub(crate) fn try_reserve<T, A: Allocator>(
    values: &mut Vec<T, A>,
    additional: usize,
) -> Result<(), TryReserveError> {
    // Amortized growth can ask for more than is representable even when
    // `additional` fits, so retry with an exact reservation before reporting.
    values
        .try_reserve(additional)
        .or_else(|_| try_reserve_exact(values, additional))
}

/// Reserves room for exactly `additional` more items in `values`.
///
/// # Errors
///
/// As for [`try_reserve`].
pub(crate) fn try_reserve_exact<T, A: Allocator>(
    values: &mut Vec<T, A>,
    additional: usize,
) -> Result<(), TryReserveError> {
    values
        .try_reserve_exact(additional)
        .map_err(|_| reserve_error::<T>(values.len(), additional))
}

/// Classifies a failure to reserve exactly `additional` items beyond `len`
/// in a `Vec<T, A>`, as std does not expose the kind of its error on stable.
fn reserve_error<T>(len: usize, additional: usize) -> TryReserveError {
    let representable = len
        .checked_add(additional)
        .is_some_and(|capacity| Layout::array::<T>(capacity).is_ok());
    if representable {
        TryReserveError::AllocError(AllocError)
    } else {
        TryReserveError::CapacityOverflow
    }
}

impl<T: for<'any> AsView<'any>, A: Allocator + Clone> CollectionRealloc for Vec<T, A> {
    fn allocator(&self) -> Self::Alloc {
        Vec::allocator(self).clone()
    }

    fn try_reserve(&mut self, additional: usize) -> Result<(), TryReserveError> {
        try_reserve(self, additional)
    }

    fn try_extend<I: IntoIterator<Item = Self::Owned>>(
        &mut self,
        iter: I,
    ) -> Result<(), TryReserveError> {
        let len = self.len();
        let mut items = iter.into_iter();
        let (additional, _) = items.size_hint();
        try_reserve(self, additional)?;

        while let Some(item) = fill_spare_capacity(self, &mut items) {
            if let Err(error) = try_reserve(self, 1) {
                // Roll back before dropping the pending item or iterator.
                self.truncate(len);
                return Err(error);
            }
            self.push(item);
        }
        Ok(())
    }

    fn reserve(&mut self, additional: usize) {
        Vec::reserve(self, additional);
    }

    fn truncate(&mut self, len: usize) {
        Vec::truncate(self, len);
    }
}

#[cfg(test)]
mod tests {
    use alloc::alloc::Global;

    use super::*;
    use crate::collection::CollectionAlloc;

    #[test]
    fn alloc_in() {
        let reserved = <Vec<u32> as CollectionAlloc>::with_capacity(4);
        assert!(reserved.capacity() >= 4);

        let collection = <Vec<u32> as CollectionAllocIn>::try_from_iter_in([1, 2, 3, 4], Global)
            .expect("allocation succeeds");
        assert_eq!(collection, [1, 2, 3, 4]);

        let infallible = <Vec<u32> as CollectionAllocIn>::from_iter_in([5, 6, 7, 8], Global);
        assert_eq!(infallible, [5, 6, 7, 8]);
    }

    #[test]
    fn alloc_in_capacity_overflow() {
        let mut collection = alloc::vec![1_u32, 2, 3, 4];
        assert_eq!(
            <Vec<u32> as CollectionAllocIn>::try_with_capacity_in(usize::MAX, Global),
            Err(TryReserveError::CapacityOverflow)
        );
        assert_eq!(
            CollectionRealloc::try_reserve(&mut collection, usize::MAX),
            Err(TryReserveError::CapacityOverflow)
        );
        assert_eq!(collection, [1, 2, 3, 4]);
    }

    #[test]
    fn try_extend() {
        let mut collection = alloc::vec![1_u32, 2];
        CollectionRealloc::try_extend(&mut collection, (3..=5).filter(|_| true))
            .expect("allocation succeeds");
        assert_eq!(collection, [1, 2, 3, 4, 5]);
    }

    /// Yields `items` while reporting `lower` as its size hint's lower bound,
    /// which may overstate the number of remaining items.
    struct Hinted<I> {
        items: I,
        lower: usize,
    }

    impl<I: Iterator<Item = u32>> Iterator for Hinted<I> {
        type Item = u32;

        fn next(&mut self) -> Option<u32> {
            self.items.next()
        }

        fn size_hint(&self) -> (usize, Option<usize>) {
            (self.lower, None)
        }
    }

    #[test]
    fn try_extend_size_hints() {
        for (len, lower) in [(0, 0), (0, 3), (5, 0), (5, 2), (5, 5), (5, 8)] {
            let expected = (0..len).collect::<Vec<_>>();

            let mut collection = alloc::vec![7_u32];
            CollectionRealloc::try_extend(
                &mut collection,
                Hinted {
                    items: 0..len,
                    lower,
                },
            )
            .expect("allocation succeeds");
            assert_eq!(collection[..1], [7]);
            assert_eq!(collection[1..], expected);

            let collected = <Vec<u32> as CollectionAllocIn>::try_from_iter_in(
                Hinted {
                    items: 0..len,
                    lower,
                },
                Global,
            )
            .expect("allocation succeeds");
            assert_eq!(collected, expected);
        }
    }

    #[test]
    fn try_extend_stops_at_first_none() {
        // Yields `1`, then `None`, then `2` if polled again.
        let items = || {
            let mut items = [Some(1_u32), None, Some(2)].into_iter();
            Hinted {
                items: core::iter::from_fn(move || items.next().flatten()),
                lower: 3,
            }
        };

        let mut collection = alloc::vec![7_u32];
        CollectionRealloc::try_extend(&mut collection, items()).expect("allocation succeeds");
        assert_eq!(collection, [7, 1]);

        let collected = <Vec<u32> as CollectionAllocIn>::try_from_iter_in(items(), Global)
            .expect("allocation succeeds");
        assert_eq!(collected, [1]);
    }

    #[test]
    fn try_extend_drops_inner_iterator_before_starting_next() {
        use core::cell::RefCell;

        // Each inner iterator needs the borrow held by its predecessor.
        let source = RefCell::new(0_u32..2);
        let items = (0..2).flat_map(|_| {
            let mut range = source.borrow_mut();
            core::iter::from_fn(move || range.next()).take(1)
        });
        let mut values = Vec::with_capacity(2);
        CollectionRealloc::try_extend(&mut values, items).expect("allocation succeeds");
        assert_eq!(values, [0, 1]);
    }

    #[test]
    fn try_from_iter_in_drops_items_before_iterator_on_panic() {
        extern crate std;
        use alloc::rc::Rc;
        use core::cell::Cell;
        use std::panic::{AssertUnwindSafe, catch_unwind};

        struct Input<'a> {
            first: Option<Vec<Rc<()>>>,
            value: &'a Rc<()>,
            count: &'a Cell<usize>,
        }

        impl Iterator for Input<'_> {
            type Item = Vec<Rc<()>>;

            fn next(&mut self) -> Option<Self::Item> {
                Some(self.first.take().expect("second poll"))
            }
        }

        impl Drop for Input<'_> {
            fn drop(&mut self) {
                self.count.set(Rc::strong_count(self.value));
            }
        }

        let value = Rc::new(());
        let count = Cell::new(0);
        let items = Input {
            first: Some(alloc::vec![Rc::clone(&value)]),
            value: &value,
            count: &count,
        };
        let result = catch_unwind(AssertUnwindSafe(|| {
            <Vec<_> as CollectionAllocIn>::try_from_iter_in(items, Global)
        }));
        assert!(result.is_err());
        assert_eq!(count.get(), 1);
    }

    #[test]
    fn try_extend_rolls_back_on_late_overflow() {
        // A zero-sized item lets the second push overflow without allocating.
        let len = usize::MAX.strict_sub(1);
        let mut values = alloc::vec![(); len];
        let items = [(); 2].into_iter().filter(|&()| true);
        assert_eq!(
            CollectionRealloc::try_extend(&mut values, items),
            Err(TryReserveError::CapacityOverflow)
        );
        assert_eq!(values.len(), len);
    }

    #[test]
    fn try_extend_rolls_back_before_dropping_iterator() {
        extern crate std;
        use std::panic::{AssertUnwindSafe, catch_unwind};

        struct PanicOnDrop;

        impl Iterator for PanicOnDrop {
            type Item = ();

            fn next(&mut self) -> Option<()> {
                Some(())
            }
        }

        impl Drop for PanicOnDrop {
            fn drop(&mut self) {
                panic!("iterator dropped");
            }
        }

        let len = usize::MAX.strict_sub(1);
        let mut values = alloc::vec![(); len];
        let result = catch_unwind(AssertUnwindSafe(|| {
            CollectionRealloc::try_extend(&mut values, PanicOnDrop)
        }));
        assert!(result.is_err());
        assert_eq!(values.len(), len);
    }

    #[test]
    fn try_extend_capacity_overflow() {
        let mut collection = alloc::vec![1_u32, 2, 3, 4];
        let items = core::iter::repeat_n(5, usize::MAX);
        assert_eq!(
            CollectionRealloc::try_extend(&mut collection, items),
            Err(TryReserveError::CapacityOverflow)
        );
        assert_eq!(collection, [1, 2, 3, 4]);
    }

    #[test]
    #[should_panic(expected = "capacity overflow")]
    fn alloc_in_capacity_overflow_panics() {
        let _ = <Vec<u32> as CollectionAllocIn>::with_capacity_in(usize::MAX, Global);
    }

    #[test]
    #[should_panic(expected = "capacity overflow")]
    fn reserve_capacity_overflow_panics() {
        let mut collection = alloc::vec![1_u32, 2, 3, 4];
        CollectionRealloc::reserve(&mut collection, usize::MAX);
    }
}
