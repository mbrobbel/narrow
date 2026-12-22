//! Nullable and non-nullable data.

use crate::{
    bitmap::Bitmap,
    buffer::{Buffer, BufferStorage},
    collection::Collection,
    length::Length,
    validity::Validity,
};

/// Nullability trait for nullable and non-nullable type constructors.
///
/// See [`NonNullable`] and [`Nullable`].
///
/// Nullability is a type constructor independent of the logical layout and
/// storage backend. The same layout can therefore describe required and
/// optional values without duplicating its implementation:
///
/// ```text
/// NonNullable: T         -> values
/// Nullable:    Option<T> -> Validity<values>
/// ```
///
/// # Examples
///
/// ```
/// use narrow::{buffer::VecBuffer, length::Length};
/// use narrow::nullability::{NonNullable, Nullability, Nullable};
///
/// let required: <NonNullable as Nullability>::Item<u8> = 1;
/// let optional: <Nullable as Nullability>::Item<u8> = Some(1);
/// assert_eq!((required, optional), (1, Some(1)));
/// assert!(!NonNullable::NULLABLE && Nullable::NULLABLE);
/// let values: <Nullable as Nullability>::Collection<Vec<u8>, VecBuffer> =
///     [Some(1), None].into_iter().collect();
/// assert_eq!(values.len(), 2);
/// ```
pub trait Nullability: sealed::Sealed {
    /// `true` iff this is [`Nullable`].
    const NULLABLE: bool;

    /// Type constructor for nullable and non-nullable items.
    type Item<T>;

    /// Values with optional validity, requiring only their length.
    ///
    /// [`NonNullable`] stores `T` directly. [`Nullable`] stores
    /// [`Validity<T, B>`](Validity) so the bitmap can use the same backend.
    /// [`FixedSizePrimitive`](crate::layout::fixed_size_primitive::FixedSizePrimitive)
    /// and [`Boolean`](crate::layout::boolean::Boolean) store this type.
    /// Put bounds such as `Copy` and `Send` on `N::Storage<T, B>` or
    /// directly on the layout. If a subtrait defines its own `Storage`,
    /// qualify that type as `<N as MyTrait>::Storage`.
    type Storage<T: Length, B: BufferStorage>: Length;

    /// Borrows the values and any explicit validity bitmap without reading rows.
    ///
    /// Required columns and all-valid columns with an omitted bitmap both
    /// return `None`. [`Self::NULLABLE`] distinguishes the two.
    ///
    /// ```
    /// use narrow::{
    ///     bitmap::Bitmap, buffer::BufferStorage, fixed_size::FixedSize,
    ///     layout::fixed_size_primitive::FixedSizePrimitive, nullability::Nullability,
    /// };
    ///
    /// fn parts<T: FixedSize, N: Nullability, B: BufferStorage>(
    ///     rows: &FixedSizePrimitive<T, N, B>,
    /// ) -> (&B::For<T>, Option<&Bitmap<B>>) {
    ///     N::as_parts::<B::For<T>, B>(rows.as_buffer())
    /// }
    /// ```
    fn as_parts<T: Length, B: BufferStorage>(
        storage: &Self::Storage<T, B>,
    ) -> (&T, Option<&Bitmap<B>>);

    /// The same storage with row access.
    ///
    /// This form preserves the owned row type in generic readers. When
    /// `N: Nullability` is generic, use [`From`] and [`Into`] to move
    /// between `N::Collection` and `N::Storage`. The private `Same` bound
    /// ensures the two names always refer to the same type.
    ///
    /// On a generic `N::Collection`, `.into()` can select the conversion
    /// to `N::Storage` even when another destination is expected. Use an
    /// explicit constructor such as `Box::new(values)` to box a collection.
    /// Pass the value directly when both sides already use `N::Collection`.
    ///
    /// ```
    /// use narrow::{
    ///     buffer::Buffer, layout::fixed_size_primitive::FixedSizePrimitive,
    ///     nullability::Nullability,
    /// };
    ///
    /// fn wrap<N: Nullability, B: Buffer>(
    ///     values: N::Collection<B::For<i32>, B>,
    /// ) -> FixedSizePrimitive<i32, N, B> {
    ///     FixedSizePrimitive::from_buffer(values.into())
    /// }
    ///
    /// fn unwrap<N: Nullability, B: Buffer>(
    ///     values: FixedSizePrimitive<i32, N, B>,
    /// ) -> N::Collection<B::For<i32>, B> {
    ///     values.into_buffer().into()
    /// }
    /// ```
    type Collection<T: Collection, B: Buffer>: Collection<Owned = Self::Item<T::Owned>>
        + From<Self::Storage<T, B>>
        + Into<Self::Storage<T, B>>
        + sealed::Same<Self::Storage<T, B>>;

    /// Maps an item using the provided function.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::nullability::{Nullability, Nullable};
    ///
    /// assert_eq!(Nullable::map(Some(2), |value| value * 2), Some(4));
    /// ```
    fn map<T, U, F: FnOnce(T) -> U>(item: Self::Item<T>, f: F) -> Self::Item<U>;

    /// Zip an item with another item.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::nullability::{Nullability, Nullable};
    ///
    /// assert_eq!(Nullable::zip(Some(1), Some(2)), Some((1, 2)));
    /// assert_eq!(Nullable::zip(Some(1), None::<u8>), None);
    /// ```
    fn zip<T, U>(item: Self::Item<T>, other: Self::Item<U>) -> Self::Item<(T, U)>;

    /// Zip item with other and apply f.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::nullability::{Nullability, NonNullable};
    ///
    /// assert_eq!(NonNullable::zip_with(1, 2, |(a, b)| a + b), 3);
    /// ```
    fn zip_with<T, U, R, F: FnOnce((T, U)) -> R>(
        item: Self::Item<T>,
        other: Self::Item<U>,
        f: F,
    ) -> Self::Item<R> {
        Self::map(Self::zip::<T, U>(item, other), f)
    }
}

pub(crate) mod sealed {
    // Rust cannot express a conditional Collection bound on Storage<T, B>.
    // Only identical types can satisfy this private bound.
    pub trait Same<T> {
        fn as_collection(values: &T) -> &Self;
        fn as_collection_mut(values: &mut T) -> &mut Self;
    }

    impl<T> Same<T> for T {
        fn as_collection(values: &T) -> &Self {
            values
        }

        fn as_collection_mut(values: &mut T) -> &mut Self {
            values
        }
    }

    /// Used to seal [`super::Nullability`].
    pub trait Sealed {}

    /// Prevent downstream implementations of [`super::Nullability`].
    impl Sealed for super::NonNullable {}
    impl Sealed for super::Nullable {}
}

/// Non-nullable types.
///
/// Implements [`Nullability`] to provide:
/// - `NonNullable::Item<T> = T`
/// - `NonNullable::Storage<T, Buffer> = T`
/// - `NonNullable::Collection<T, Buffer> = T`
///
/// The identity constructor represents Arrow fields that need no validity
/// bitmap, so required data keeps exactly its underlying physical layout.
///
/// # Examples
///
/// ```
/// use narrow::nullability::{NonNullable, Nullability};
///
/// let value: <NonNullable as Nullability>::Item<u8> = 1;
/// assert_eq!(value, 1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NonNullable;

impl Nullability for NonNullable {
    const NULLABLE: bool = false;

    /// Non-nullable items are just `T`.
    type Item<T> = T;

    /// Non-nullable collections are just `T`.
    type Storage<T: Length, B: BufferStorage> = T;
    type Collection<T: Collection, B: Buffer> = Self::Storage<T, B>;

    fn as_parts<T: Length, B: BufferStorage>(
        storage: &Self::Storage<T, B>,
    ) -> (&T, Option<&Bitmap<B>>) {
        (storage, None)
    }

    fn map<T, U, F: FnOnce(T) -> U>(item: Self::Item<T>, f: F) -> Self::Item<U> {
        f(item)
    }
    fn zip<T, U>(item: Self::Item<T>, other: Self::Item<U>) -> Self::Item<(T, U)> {
        (item, other)
    }
}

/// Nullable types.
///
/// Implements [`Nullability`] to provide:
/// - `Nullable::Item<T> = Option<T>`
/// - `Nullable::Storage<T, Buffer> = Validity<T, Buffer>`
/// - `Nullable::Collection<T, Buffer> = Validity<T, Buffer>`
///
/// `Option` appears at the item boundary while [`Validity`] keeps Arrow's
/// value and validity buffers separate in the collection representation.
///
/// # Examples
///
/// ```
/// use narrow::nullability::{Nullability, Nullable};
///
/// let value: <Nullable as Nullability>::Item<u8> = None;
/// assert_eq!(value, None);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nullable;

impl Nullability for Nullable {
    const NULLABLE: bool = true;

    /// Nullable items are wrapped in an [`Option`].
    type Item<T> = Option<T>;

    /// Nullable collections are wrapped with optional validity bitmap
    /// storage.
    type Storage<T: Length, B: BufferStorage> = Validity<T, B>;
    type Collection<T: Collection, B: Buffer> = Self::Storage<T, B>;

    fn as_parts<T: Length, B: BufferStorage>(
        storage: &Self::Storage<T, B>,
    ) -> (&T, Option<&Bitmap<B>>) {
        storage.as_parts()
    }

    fn map<T, U, F: FnOnce(T) -> U>(item: Self::Item<T>, f: F) -> Self::Item<U> {
        item.map(f)
    }
    fn zip<T, U>(item: Self::Item<T>, other: Self::Item<U>) -> Self::Item<(T, U)> {
        item.zip(other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zip() {
        assert_eq!(NonNullable::zip(1, 2), (1, 2));
        assert_eq!(Nullable::zip::<i32, i32>(None, None), None);
        assert_eq!(Nullable::zip::<_, i32>(Some(1), None), None);
        assert_eq!(Nullable::zip::<i32, _>(None, Some(2)), None);
        assert_eq!(Nullable::zip(Some(1), Some(2)), Some((1, 2)));
    }

    #[test]
    fn generic() {
        #[derive(Debug, PartialEq)]
        struct Add<Nulls: Nullability>(Nulls::Item<u8>);

        impl<Nulls: Nullability> Add<Nulls> {
            fn add(self, other: Self) -> Nulls::Item<u8> {
                Nulls::zip_with(self.0, other.0, |(a, b)| a + b)
            }
        }

        assert_eq!(Add::<NonNullable>(1).add(Add(2)), 3);
        assert_eq!(Add::<Nullable>(Some(1)).add(Add(Some(2))), Some(3));
        assert_eq!(Add::<Nullable>(Some(1)).add(Add(None)), None);
    }
}
