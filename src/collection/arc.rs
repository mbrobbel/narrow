extern crate alloc;

use crate::collection::slice::SliceViews;
use alloc::sync::Arc;
use core::ops::Range;

use crate::collection::{Collection, slice::SliceIntoIter, view::AsView};

impl<T: for<'any> AsView<'any>> Collection for Arc<[T]> {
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

    type IntoIter = SliceIntoIter<Self, T>;

    fn into_iter_owned(self) -> Self::IntoIter {
        self.into()
    }
}
