extern crate alloc;

use crate::collection::slice::SliceViews;
use alloc::{boxed::Box, vec::Vec};
use core::{
    alloc::{AllocError, Allocator},
    ops::Range,
};

use crate::collection::{Collection, CollectionAllocIn, TryReserveError, view::AsView};

impl<T: for<'any> AsView<'any>, A: Allocator> Collection for Box<[T], A> {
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

impl<T: for<'any> AsView<'any>, A: Allocator + Clone> CollectionAllocIn for Box<[T], A> {
    type Alloc = A;

    fn with_capacity_in(capacity: usize, alloc: Self::Alloc) -> Self {
        Vec::with_capacity_in(capacity, alloc).into_boxed_slice()
    }

    fn from_iter_in<I: IntoIterator<Item = Self::Owned>>(iter: I, alloc: Self::Alloc) -> Self {
        let values = <Vec<T, A> as CollectionAllocIn>::from_iter_in(iter, alloc);
        // An allocator that cannot provide a second buffer may still shrink.
        box_without_shrinking(values).unwrap_or_else(Vec::into_boxed_slice)
    }

    fn try_with_capacity_in(capacity: usize, alloc: Self::Alloc) -> Result<Self, TryReserveError> {
        let values = <Vec<T, A> as CollectionAllocIn>::try_with_capacity_in(capacity, alloc)?;
        box_without_shrinking(values).map_err(|_| AllocError.into())
    }

    fn try_from_iter_in<I: IntoIterator<Item = Self::Owned>>(
        iter: I,
        alloc: Self::Alloc,
    ) -> Result<Self, TryReserveError> {
        let values = <Vec<T, A> as CollectionAllocIn>::try_from_iter_in(iter, alloc)?;
        box_without_shrinking(values).map_err(|_| AllocError.into())
    }
}

/// Returns the original vector if an exact allocation is unavailable.
fn box_without_shrinking<T, A: Allocator + Clone>(
    values: Vec<T, A>,
) -> Result<Box<[T], A>, Vec<T, A>> {
    if size_of::<T>() == 0 || values.len() == values.capacity() {
        return Ok(values.into_boxed_slice());
    }

    let mut exact = Vec::new_in(Vec::allocator(&values).clone());
    // The length already fits in a vector. Even an exact reservation may
    // provide more capacity than requested.
    if exact.try_reserve_exact(values.len()).is_err() || exact.capacity() != values.len() {
        return Err(values);
    }
    for value in values {
        exact.push(value);
    }
    Ok(exact.into_boxed_slice())
}
