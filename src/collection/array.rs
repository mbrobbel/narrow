use crate::collection::slice::SliceViews;
use core::{array, ops::Range};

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

    fn collect_owned_range<B: FromIterator<Self::Owned>>(&self, range: Range<usize>) -> B {
        self[range].into_iter_owned().collect()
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
