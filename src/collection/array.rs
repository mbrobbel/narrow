use crate::collection::slice::{SliceViews, iter_owned};
use core::{array, iter::FusedIterator, ops::Range};

use crate::collection::{Collection, view::AsView};

impl<T: for<'any> AsView<'any>, const N: usize> Collection for [T; N] {
    type View<'collection>
        = <T as AsView<'collection>>::View
    where
        Self: 'collection;

    type Owned = T;

    fn view(&self, index: usize) -> Option<Self::View<'_>> {
        self.get(index).map(AsView::as_view)
    }

    #[inline]
    fn iter_owned_range(
        &self,
        range: Range<usize>,
    ) -> impl ExactSizeIterator<Item = Self::Owned> + DoubleEndedIterator + FusedIterator + Clone
    {
        iter_owned(&self[range])
    }

    type Iter<'collection>
        = SliceViews<'collection, T>
    where
        Self: 'collection;

    fn iter_views(&self) -> Self::Iter<'_> {
        SliceViews::new(self)
    }

    type IntoIter = array::IntoIter<T, N>;

    fn into_iter_owned(self) -> Self::IntoIter {
        <Self as IntoIterator>::into_iter(self)
    }
}
