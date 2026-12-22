//! Fixed-size types.

use core::{mem, ops::Deref};

use crate::{layout::ArrayItem, nullability::NonNullable};

/// Fixed-size types.
///
/// This sealed set identifies scalar types that can be stored in Arrow's
/// contiguous, fixed-width value buffers. Sealing prevents unsupported
/// representations from entering layouts that rely on this guarantee.
/// Each scalar is its own [`ArrayItem::Base`]. Optionality belongs to the
/// surrounding `Option<T>`, so the scalar itself is always [`NonNullable`].
///
/// None of these types have interior mutability, so memory borrowed as a
/// slice of them cannot change while it is borrowed. `narrow-ffi` relies on
/// this to export buffers of any [`Buffer`](crate::buffer::Buffer) soundly.
///
/// # Examples
///
/// ```
/// use narrow::fixed_size::FixedSize;
///
/// assert_eq!(u32::SIZE, 4);
/// ```
pub trait FixedSize:
    ArrayItem<Base = Self, Nulls = NonNullable> + Copy + sealed::Sealed + 'static
{
    /// The size of this type in bytes.
    const SIZE: usize = mem::size_of::<Self>();
}

impl FixedSize for u8 {}
impl FixedSize for u16 {}
impl FixedSize for u32 {}
impl FixedSize for u64 {}
impl FixedSize for u128 {}
impl FixedSize for usize {}

impl FixedSize for i8 {}
impl FixedSize for i16 {}
impl FixedSize for i32 {}
impl FixedSize for i64 {}
impl FixedSize for i128 {}
impl FixedSize for isize {}

impl FixedSize for f32 {}
impl FixedSize for f64 {}

/// An array with `N` `FixedSize` items per item.
///
/// Just using [T; N] causes overlapping impls.
///
/// The newtype distinguishes one fixed-width scalar made of `N` values from an
/// Arrow fixed-size list. The distinction is expressed entirely in the type:
///
/// ```text
/// [T; N]                       -> fixed-size list layout
/// FixedSizeArray<T, N>         -> fixed-width primitive layout
/// ```
///
/// # Examples
///
/// ```
/// use narrow::fixed_size::FixedSizeArray;
///
/// let value = FixedSizeArray::from([1_u16, 2]);
/// assert_eq!(*value, [1, 2]);
/// ```
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FixedSizeArray<T: FixedSize, const N: usize>([T; N]);

impl<T: FixedSize, const N: usize> Default for FixedSizeArray<T, N>
where
    [T; N]: Default,
{
    fn default() -> Self {
        Self(Default::default())
    }
}

impl<T: FixedSize, const N: usize> From<[T; N]> for FixedSizeArray<T, N> {
    fn from(value: [T; N]) -> Self {
        Self(value)
    }
}

impl<T: FixedSize, const N: usize> Deref for FixedSizeArray<T, N> {
    type Target = [T; N];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T: FixedSize, const N: usize> FixedSize for FixedSizeArray<T, N> {}

mod sealed {
    /// Implemented only for types without interior mutability: `narrow-ffi`
    /// export is unsound for a [`FixedSize`](super::FixedSize) type with it.
    pub trait Sealed {}

    impl Sealed for u8 {}
    impl Sealed for u16 {}
    impl Sealed for u32 {}
    impl Sealed for u64 {}
    impl Sealed for u128 {}
    impl Sealed for usize {}

    impl Sealed for i8 {}
    impl Sealed for i16 {}
    impl Sealed for i32 {}
    impl Sealed for i64 {}
    impl Sealed for i128 {}
    impl Sealed for isize {}

    impl Sealed for f32 {}
    impl Sealed for f64 {}

    impl<T: super::FixedSize, const N: usize> Sealed for super::FixedSizeArray<T, N> {}
}
