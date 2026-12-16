extern crate alloc;

use crate::{collection::owned::IntoOwned, fixed_size::FixedSize};
use alloc::vec::Vec;
use core::{
    iter::{Cloned, Copied, FusedIterator},
    slice::Iter,
};

/// Convert items into views.
///
/// This is the dual of [`IntoOwned`]: copyable Arrow scalars remain values,
/// while variable-size values become borrowed slices. Collections can
/// therefore expose the cheapest useful item representation through one API.
///
/// # Examples
///
/// ```
/// use narrow::collection::view::AsView;
///
/// let values = vec![1, 2];
/// let view: &[i32] = values.as_view();
/// assert_eq!(view, [1, 2]);
/// ```
pub trait AsView<'collection>: Sized {
    /// The view type.
    type View: Copy + IntoOwned<Self> + 'collection;

    /// Returns a view of self.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::collection::view::AsView;
    ///
    /// let values = vec![1, 2];
    /// assert_eq!(values.as_view(), &[1, 2]);
    /// ```
    fn as_view(&'collection self) -> Self::View;

    /// Iterator that materializes the values of a borrowed slice.
    ///
    /// Custom implementations can use [`SliceOwnedRange`](super::slice::SliceOwnedRange)
    /// with [`slice_owned`](super::slice::slice_owned) to convert items through their views.
    type SliceOwned: ExactSizeIterator<Item = Self> + DoubleEndedIterator + FusedIterator + Clone
    where
        Self: 'collection;

    /// Yields one owned value per item, in order, equivalent to calling
    /// [`AsView::as_view`] and [`IntoOwned::into_owned`] on each item.
    /// Scalars can use [`copied()`](Iterator::copied) to avoid a call per value.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::collection::view::AsView;
    ///
    /// let mut values = u32::slice_owned(&[1, 2]);
    /// assert_eq!(values.next_back(), Some(2));
    /// ```
    fn slice_owned(slice: &'collection [Self]) -> Self::SliceOwned;
}

impl<'a> AsView<'a> for bool {
    type View = bool;

    fn as_view(&'a self) -> bool {
        *self
    }

    type SliceOwned = Copied<Iter<'a, Self>>;

    fn slice_owned(slice: &'a [Self]) -> Self::SliceOwned {
        slice.iter().copied()
    }
}

#[diagnostic::do_not_recommend]
impl<'a, T: FixedSize> AsView<'a> for T {
    type View = T;

    fn as_view(&'a self) -> T {
        *self
    }

    type SliceOwned = Copied<Iter<'a, Self>>;

    fn slice_owned(slice: &'a [Self]) -> Self::SliceOwned {
        slice.iter().copied()
    }
}

#[diagnostic::do_not_recommend]
impl<'a, T: 'a + Clone, const N: usize> AsView<'a> for [T; N] {
    type View = &'a [T; N];

    fn as_view(&'a self) -> &'a [T; N] {
        self
    }

    type SliceOwned = Cloned<Iter<'a, Self>>;

    fn slice_owned(slice: &'a [Self]) -> Self::SliceOwned {
        slice.iter().cloned()
    }
}

impl<'collection, T: Clone + 'collection> AsView<'collection> for Vec<T> {
    type View = &'collection [T];

    fn as_view(&'collection self) -> Self::View {
        self
    }

    type SliceOwned = Cloned<Iter<'collection, Self>>;

    fn slice_owned(slice: &'collection [Self]) -> Self::SliceOwned {
        slice.iter().cloned()
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use crate::collection::Collection;
    use alloc::vec;

    use super::*;

    #[test]
    #[expect(clippy::perf, clippy::unwrap_used)]
    fn view() {
        let a = vec![1, 2, 3, 4];
        assert_eq!(a[0].as_view(), 1);

        let b = [1, 2, 3, 4];
        assert_eq!(b.as_view(), &[1, 2, 3, 4]);

        let c = [1, 2, 3, 4].as_slice();
        assert_eq!(c.view(2), Some(3));

        let d = vec![vec![1, 2], vec![3, 4]];
        assert_eq!(d.view(0), Some([1, 2].as_slice()));
        assert_eq!(d.view(1).unwrap().view(1), Some(4));
    }
}
