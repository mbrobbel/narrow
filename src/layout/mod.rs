//! Physical memory layouts.

extern crate alloc;

use alloc::vec::Vec;

use crate::{
    buffer::Buffer,
    collection::Collection,
    fixed_size::FixedSize,
    layout::{
        boolean::Boolean, fixed_size_list::FixedSizeList, fixed_size_primitive::FixedSizePrimitive,
        variable_size_list::VariableSizeList,
    },
    nullability::{NonNullable, Nullability, Nullable},
};

pub mod boolean;
pub mod fixed_size_list;
pub mod fixed_size_primitive;
pub mod null;
pub mod variable_size_binary;
pub mod variable_size_list;

/// A physical memory layout.
///
/// This marker is the endpoint of type-level layout selection. Requiring
/// [`Collection`] ensures every selected Arrow representation has the same
/// access and construction vocabulary.
///
/// # Examples
///
/// ```
/// use narrow::layout::{MemoryLayout, fixed_size_primitive::FixedSizePrimitive};
///
/// fn assert_memory_layout<T: MemoryLayout>() {}
/// assert_memory_layout::<FixedSizePrimitive<i32>>();
/// ```
pub trait MemoryLayout: Collection {}

/// Selects the default physical layout for a base type and nullability.
///
/// Implement `Layout<NonNullable>` to store `T`. Also implement
/// `Layout<Nullable>` to store `Option<T>`. A single implementation generic
/// over [`Nullability`] can supply both layouts, as for primitives and lists.
///
/// Each layout returns the requested Rust item when reading an owned row.
/// How it represents missing values is up to the layout.
///
/// # Examples
///
/// ```
/// use narrow::{buffer::VecBuffer, layout::{Layout, boolean::Boolean}, nullability::NonNullable};
///
/// fn assert_layout<T: Layout<NonNullable, Memory<VecBuffer> = Boolean>>() {}
/// assert_layout::<bool>();
/// ```
///
/// ```
/// use narrow::{buffer::Buffer, collection::Collection, layout::Layout, nullability::Nullability};
///
/// fn first<T: Layout<N>, N: Nullability, S: Buffer>(rows: &T::Memory<S>) -> Option<N::Item<T>> {
///     rows.owned(0)
/// }
/// ```
///
/// Generic code that needs both forms can request both layouts.
///
/// ```
/// use narrow::{array::Array, layout::Layout, nullability::{NonNullable, Nullable}};
///
/// fn columns<T: Layout<NonNullable> + Layout<Nullable>>(a: &Array<T>, b: &Array<Option<T>>) {}
/// ```
pub trait Layout<Nulls: Nullability>: Sized {
    /// The Arrow representation for the selected buffer storage.
    type Memory<Storage: Buffer>: MemoryLayout<Owned = Nulls::Item<Self>>;
}

/// Decomposes a Rust array item into its base type and outer nullability.
///
/// A storage backend can use these types without choosing a [`Buffer`].
/// [`Memory`] combines them with a buffer to select a concrete layout.
///
/// ```text
/// Item                       Base               Nulls
/// i32                        i32                NonNullable
/// Option<i32>                i32                Nullable
/// Option<Vec<Option<i32>>>   Vec<Option<i32>>   Nullable
/// ```
///
/// A list's child selects its own layout. The unit type `()` uses
/// [`NonNullable`] because its Rust item has no outer `Option`. Its Arrow
/// [`null::Nulls`] layout still represents every row as null.
///
/// # Examples
///
/// ```
/// use narrow::{layout::ArrayItem, nullability::{NonNullable, Nullable}};
///
/// fn required<I: ArrayItem<Base = i32, Nulls = NonNullable>>() {}
/// fn optional<I: ArrayItem<Base = i32, Nulls = Nullable>>() {}
/// required::<i32>();
/// optional::<Option<i32>>();
/// ```
///
/// Every base type supports a required column. A nullable layout alone
/// cannot establish that guarantee.
///
/// ```compile_fail,E0277
/// use narrow::{layout::{ArrayItem, Layout}, nullability::Nullable};
///
/// fn assert_item<I: ArrayItem>() {}
/// fn missing_required_layout<T: Layout<Nullable>>() {
///     assert_item::<Option<T>>();
/// }
/// ```
///
/// A second `Option` would need another level of validity for the same column.
///
/// ```compile_fail,E0277
/// use narrow::layout::ArrayItem;
///
/// fn assert_item<I: ArrayItem>() {}
/// assert_item::<Option<Option<i32>>>();
/// ```
pub trait ArrayItem: Sized {
    /// The required item type, with layouts for itself and this column.
    type Base: Layout<NonNullable> + Layout<Self::Nulls>;

    /// Reapplying this nullability to the base type recovers the item.
    type Nulls: Nullability<Item<Self::Base> = Self>;
}

/// The default physical layout of item `I` in the given [`Buffer`] storage.
///
/// Different physical layouts can return the same Rust item. For example,
/// `Vec<T>` selects 32-bit offsets by default. A field can use
/// [`VariableSizeList`] with 64-bit offsets and still return `Vec<T>`.
///
/// # Examples
///
/// ```
/// use narrow::{
///     buffer::VecBuffer, collection::Collection,
///     layout::{Memory, MemoryLayout, variable_size_list::VariableSizeList},
///     nullability::Nullable,
/// };
///
/// type Row = Option<Vec<Option<i32>>>;
/// fn first(rows: &impl MemoryLayout<Owned = Row>) -> Option<Row> {
///     rows.owned(0)
/// }
///
/// let rows = [Some(vec![Some(1), None]), None];
/// let standard: Memory<Row, VecBuffer> = rows.clone().into_iter().collect();
/// let large: VariableSizeList<Option<i32>, Nullable, i64> = rows.into_iter().collect();
/// assert_eq!(first(&standard), first(&large));
/// ```
pub type Memory<I, Storage> =
    <<I as ArrayItem>::Base as Layout<<I as ArrayItem>::Nulls>>::Memory<Storage>;

impl<T: Layout<NonNullable>> ArrayItem for T {
    type Base = T;
    type Nulls = NonNullable;
}

impl<T: Layout<NonNullable> + Layout<Nullable>> ArrayItem for Option<T> {
    type Base = T;
    type Nulls = Nullable;
}

impl<Nulls: Nullability> Layout<Nulls> for bool {
    type Memory<Storage: Buffer> = Boolean<Nulls, Storage>;
}

impl<T: FixedSize, Nulls: Nullability> Layout<Nulls> for T {
    type Memory<Storage: Buffer> = FixedSizePrimitive<T, Nulls, Storage>;
}

impl<T: ArrayItem, const N: usize, Nulls: Nullability> Layout<Nulls> for [T; N] {
    type Memory<Storage: Buffer> = FixedSizeList<T, N, Nulls, Storage>;
}

impl<T: ArrayItem, Nulls: Nullability> Layout<Nulls> for Vec<T> {
    type Memory<Storage: Buffer> = VariableSizeList<T, Nulls, i32, Storage>;
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use crate::{
        array::Array,
        buffer::{Buffer, VecBuffer},
        collection::Collection,
        fixed_size::{FixedSize, FixedSizeArray},
        layout::{
            ArrayItem, Layout, boolean::Boolean, fixed_size_list::FixedSizeList,
            fixed_size_primitive::FixedSizePrimitive, variable_size_list::VariableSizeList,
        },
        nullability::{NonNullable, Nullable},
    };

    fn assert_memory<T: ArrayItem, M>()
    where
        T::Base: Layout<T::Nulls, Memory<VecBuffer> = M>,
    {
    }

    #[test]
    fn array_item_selects_nullability() {
        assert_memory::<(), super::null::Nulls>();
        assert_memory::<bool, Boolean<NonNullable, VecBuffer>>();
        assert_memory::<Option<bool>, Boolean<Nullable, VecBuffer>>();
        assert_memory::<i32, FixedSizePrimitive<i32, NonNullable, VecBuffer>>();
        assert_memory::<Option<i32>, FixedSizePrimitive<i32, Nullable, VecBuffer>>();
        assert_memory::<FixedSizeArray<i32, 2>, FixedSizePrimitive<FixedSizeArray<i32, 2>>>();
        assert_memory::<[i32; 2], FixedSizeList<i32, 2>>();
        assert_memory::<[Option<i32>; 2], FixedSizeList<Option<i32>, 2>>();
        assert_memory::<Option<[Option<i32>; 2]>, FixedSizeList<Option<i32>, 2, Nullable>>();
        assert_memory::<Vec<Option<i32>>, VariableSizeList<Option<i32>>>();
        assert_memory::<Option<Vec<Option<i32>>>, VariableSizeList<Option<i32>, Nullable>>();
    }

    #[test]
    fn every_base_supports_a_required_column() {
        fn first<I: ArrayItem, S: Buffer>(column: &Array<I::Base, S>) -> Option<I::Base> {
            column.owned(0)
        }

        let column: Array<Vec<Option<i32>>> = [alloc::vec![None]].into_iter().collect();
        assert_eq!(
            first::<Option<Vec<Option<i32>>>, _>(&column),
            Some(alloc::vec![None])
        );
    }

    #[test]
    fn fixed_size_item_keeps_its_primitive_layout() {
        fn values<T: FixedSize + ArrayItem, S: Buffer>(
            column: &Array<T, S>,
        ) -> &FixedSizePrimitive<T, NonNullable, S> {
            column.as_buffer()
        }

        let column: Array<i32> = [1, 2].into_iter().collect();
        assert!(core::ptr::eq(values(&column), column.as_buffer()));
    }
}
