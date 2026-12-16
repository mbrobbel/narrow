use core::{borrow::Borrow, iter::FusedIterator, marker::PhantomData, ops::Range, slice};

use crate::collection::{Collection, owned::IntoOwned, view::AsView};

/// An iterator that converts each view in a slice to an owned item.
pub type SliceOwnedRange<'a, T> = core::iter::Map<slice::Iter<'a, T>, fn(&'a T) -> T>;

/// Implements [`AsView::slice_owned`] by converting each item's view.
#[inline]
pub fn slice_owned<'a, T: AsView<'a>>(slice: &'a [T]) -> SliceOwnedRange<'a, T> {
    slice.iter().map(|value| value.as_view().into_owned())
}

impl<T: for<'any> AsView<'any>> Collection for &[T] {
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

/// An iterator over the views of a slice's items.
///
/// A named iterator rather than `Map<slice::Iter<'_, T>, fn(&T) -> View>`:
/// calling through the function pointer in that type is an indirect call,
/// while this iterator calls [`AsView::as_view`] statically.
///
/// # Examples
///
/// ```
/// use narrow::collection::slice::SliceViews;
///
/// let values = [1, 2];
/// assert_eq!(SliceViews::new(&values).collect::<Vec<_>>(), [1, 2]);
/// ```
#[derive(Clone, Debug)]
pub struct SliceViews<'collection, T> {
    /// The underlying slice iterator.
    iter: slice::Iter<'collection, T>,
}

impl<'collection, T> SliceViews<'collection, T> {
    /// Returns an iterator over the views of `slice`'s items.
    #[must_use]
    pub fn new(slice: &'collection [T]) -> Self {
        Self { iter: slice.iter() }
    }
}

impl<'collection, T: AsView<'collection>> Iterator for SliceViews<'collection, T> {
    type Item = T::View;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next().map(AsView::as_view)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }

    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        self.iter.nth(n).map(AsView::as_view)
    }
}

impl<'collection, T: AsView<'collection>> DoubleEndedIterator for SliceViews<'collection, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.iter.next_back().map(AsView::as_view)
    }
}

impl<'collection, T: AsView<'collection>> ExactSizeIterator for SliceViews<'collection, T> {}

impl<'collection, T: AsView<'collection>> FusedIterator for SliceViews<'collection, T> {}

/// An iterator over a slice that turns views into owned instances.
///
/// A borrowed slice still needs to satisfy [`Collection::into_iter_owned`].
/// This adapter materializes one view at a time, avoiding an intermediate
/// collection.
///
/// `collect` and `fold` run over the remaining slice directly, so prefer them
/// over stepping with `next`, which `Vec::extend` does.
///
/// # Examples
///
/// ```
/// use narrow::collection::{Collection, slice::SliceIntoIter};
///
/// let values = [1, 2];
/// let iter: SliceIntoIter<&[i32], i32> = values.as_slice().into_iter_owned();
/// assert_eq!(iter.collect::<Vec<_>>(), [1, 2]);
/// ```
#[derive(Debug)]
pub struct SliceIntoIter<T, U> {
    /// The item that can be borrowed as slice
    slice: T,
    /// The current index
    index: usize,
    /// Item type
    _ty: PhantomData<U>,
}

impl<T: Borrow<[U]>, U: for<'slice> AsView<'slice>> SliceIntoIter<T, U> {
    /// Returns an iterator over the remaining items, without advancing this
    /// iterator.
    ///
    /// Consuming methods delegate to it so they run over the slice iterator
    /// directly, keeping its specializations, such as those of `collect`.
    fn remaining(&self) -> impl Iterator<Item = U> {
        // Keep the conversion statically dispatched when folding the slice.
        self.slice
            .borrow()
            .get(self.index..)
            .unwrap_or_default()
            .iter()
            .map(|item| item.as_view().into_owned())
    }
}

impl<T: Borrow<[U]>, U: for<'slice> AsView<'slice>> Iterator for SliceIntoIter<T, U> {
    type Item = U;

    fn next(&mut self) -> Option<Self::Item> {
        self.slice
            .borrow()
            .get(self.index)
            .inspect(|_| {
                self.index = self.index.strict_add(1);
            })
            .map(|item| item.as_view().into_owned())
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.slice.borrow().len().strict_sub(self.index);
        (remaining, Some(remaining))
    }

    fn fold<B, F: FnMut(B, Self::Item) -> B>(self, init: B, f: F) -> B {
        self.remaining().fold(init, f)
    }

    fn collect<B: FromIterator<Self::Item>>(self) -> B {
        self.remaining().collect()
    }
}

impl<T: Borrow<[U]>, U: for<'slice> AsView<'slice>> ExactSizeIterator for SliceIntoIter<T, U> {}

impl<T, U> From<T> for SliceIntoIter<T, U> {
    fn from(slice: T) -> Self {
        Self {
            slice,
            index: 0,
            _ty: PhantomData,
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use super::*;
    use alloc::{vec, vec::Vec};

    #[test]
    fn slice_into_iter_size_hint() {
        let input = [1, 2, 3, 4].as_slice();
        let mut iter = SliceIntoIter::from(input);
        assert_eq!(iter.size_hint(), (4, Some(4)));
        let _ = Iterator::next(&mut iter);
        assert_eq!(iter.size_hint(), (3, Some(3)));
        let _ = iter.nth(2);
        assert_eq!(iter.size_hint(), (0, Some(0)));
        let _ = Iterator::next(&mut iter);
        assert_eq!(iter.size_hint(), (0, Some(0)));
    }

    #[test]
    fn slice_into_iter_consuming() {
        let input = [1, 2, 3, 4].as_slice();
        let fresh = || SliceIntoIter::<_, i32>::from(input);
        let advanced = || {
            let mut iter = fresh();
            assert_eq!(Iterator::next(&mut iter), Some(1));
            iter
        };
        let exhausted = || {
            let mut iter = fresh();
            assert_eq!(iter.nth(4), None);
            iter
        };

        assert_eq!(fresh().collect::<Vec<_>>(), [1, 2, 3, 4]);
        assert_eq!(advanced().collect::<Vec<_>>(), [2, 3, 4]);
        assert_eq!(exhausted().collect::<Vec<_>>(), []);

        assert_eq!(fresh().fold(0, |acc, x| acc * 10 + x), 1234);
        assert_eq!(advanced().fold(0, |acc, x| acc * 10 + x), 234);
        assert_eq!(exhausted().fold(0, |acc, x| acc * 10 + x), 0);

        let empty = SliceIntoIter::<_, i32>::from([].as_slice());
        assert_eq!(empty.collect::<Vec<_>>(), []);
    }

    #[test]
    fn slice_into_iter_nested() {
        let input = [Some(1), None, Some(3)].as_slice();
        let mut iter = SliceIntoIter::<_, Option<i32>>::from(input);
        assert_eq!(Iterator::next(&mut iter), Some(Some(1)));
        assert_eq!(iter.collect::<Vec<_>>(), [None, Some(3)]);

        let lists = [vec![1], vec![], vec![2, 3]];
        let mut lists_iter = SliceIntoIter::<_, Vec<i32>>::from(lists.as_slice());
        assert_eq!(lists_iter.nth(1), Some(vec![]));
        assert_eq!(lists_iter.collect::<Vec<_>>(), [vec![2, 3]]);
    }
}
