//! Assemble the same layouts over opaque allocations and readable slices.

use narrow::{
    bitmap::{Bitmap, BitmapError, ValidityBitmap},
    buffer::{Buffer, BufferRef, BufferStorage, SliceBuffer},
    collection::{
        ChildRef, Collection,
        flatten::{Flatten, FlattenError},
    },
    fixed_size::FixedSize,
    layout::{boolean::Boolean, fixed_size_primitive::FixedSizePrimitive},
    length::Length,
    nullability::{NonNullable, Nullability, Nullable},
    validity::{Validity, ValidityError},
};

struct Opaque;

#[derive(Debug)]
struct Allocation<T>(Box<[T]>);

impl<T> Length for Allocation<T> {
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl BufferStorage for Opaque {
    type For<T: FixedSize> = Allocation<T>;
}

#[test]
fn primitive_storage_preserves_the_allocation_and_omitted_mask() {
    let values = Allocation(Box::new([2_i32, 3, 5]));
    let ptr = values.0.as_ptr();
    let required = FixedSizePrimitive::<i32, NonNullable, Opaque>::from_buffer(values);
    assert_eq!(required.len(), 3);
    assert_eq!(required.as_buffer().0.as_ptr(), ptr);

    let optional = FixedSizePrimitive::<i32, Nullable, Opaque>::from_buffer(
        Validity::from_collection(required.into_buffer()),
    );
    assert_eq!(optional.len(), 3);
    assert!(optional.as_buffer().as_parts().1.is_none());
    let (values, mask) = optional.into_buffer().into_parts();
    assert!(mask.is_none());
    assert_eq!(values.0.as_ptr(), ptr);
}

#[test]
fn bitmap_recovers_opaque_buffer_before_retry() {
    let bytes = Allocation(Box::new([0b1010_0000_u8]));
    let ptr = bytes.0.as_ptr();
    let error = Bitmap::<Opaque>::try_from_parts_recover(bytes, 3, usize::MAX).unwrap_err();
    assert_eq!(
        error.kind(),
        BitmapError::OutOfBounds {
            offset: usize::MAX,
            bits: 3,
            bytes: 1
        }
    );
    let (bytes, bits, offset) = error.into_parts();
    assert_eq!((bytes.0.as_ptr(), bits, offset), (ptr, 3, usize::MAX));
    let mask = Bitmap::<Opaque>::try_from_parts_recover(bytes, bits, 5).unwrap();
    assert_eq!(mask.bit_offset(), 5);
    assert_eq!(mask.len(), bits);
    assert_eq!(mask.as_buffer().0.as_ptr(), ptr);
}

#[test]
fn required_and_implicit_validity_borrow_the_same_values() {
    let values = Allocation(Box::new([1_i32]));
    let (required, mask) = NonNullable::as_parts::<_, Opaque>(&values);
    assert!(mask.is_none());
    let ptr = required.0.as_ptr();
    let rows = Validity::<_, Opaque>::from_collection(values);
    let (optional, bits) = Nullable::as_parts::<_, Opaque>(&rows);
    assert!(bits.is_none());
    assert_eq!(optional.0.as_ptr(), ptr);
}

fn flags<B: BufferStorage>(values: B::For<u8>, bits: B::For<u8>) -> Boolean<Nullable, B> {
    let values = Boolean::<NonNullable, B>::from_buffer(Bitmap::from_parts(values, 3, 7));
    let mask = Bitmap::from_parts(bits, values.len(), 1);
    Boolean::from_buffer(Validity::from_parts(values.into_buffer(), mask))
}

#[test]
fn boolean_storage_preserves_independent_bit_offsets() {
    let values = Allocation(Box::new([0x80_u8, 0x01]));
    let bits = Allocation(Box::new([0b1010_u8]));
    let ptrs = (values.0.as_ptr(), bits.0.as_ptr());
    let stored = flags::<Opaque>(values, bits);
    assert_eq!(stored.len(), 3);
    let (values, mask) = Nullable::as_parts::<_, Opaque>(stored.as_buffer());
    let mask = mask.unwrap();
    assert_eq!(values.bit_offset(), 7);
    assert_eq!(mask.bit_offset(), 1);
    assert_eq!(mask.as_buffer().0.as_ptr(), ptrs.1);

    let (values, mask) = stored.into_buffer().into_parts();
    let (values, _, _) = values.into_parts();
    let (bits, _, _) = mask.unwrap().into_parts();
    assert_eq!((values.0.as_ptr(), bits.0.as_ptr()), ptrs);
    let rows = flags::<SliceBuffer>(&values.0, &bits.0);
    assert_eq!(rows.view(0), Some(Some(true)));
    assert_eq!(rows.view(1), Some(None));
    assert_eq!(rows.view(2), Some(Some(false)));
    assert_eq!(rows.view(3), None);
}

#[test]
fn generic_readers_retain_the_collection_and_owned_row_types() {
    fn first<N: Nullability, B: Buffer>(
        values: N::Collection<B::For<i32>, B>,
    ) -> Option<N::Item<i32>>
    where
        N::Storage<B::For<i32>, B>: Copy,
    {
        let rows = FixedSizePrimitive::<i32, N, B>::from_buffer(values.into());
        let recovered: N::Collection<B::For<i32>, B> = rows.into_buffer().into();
        assert_eq!(recovered.len(), rows.buffer_ref().len());
        rows.owned(0)
    }

    assert_eq!(first::<NonNullable, SliceBuffer>(&[1]), Some(1));
    let mask = Bitmap::from_parts(&[0x80][..], 1, 7);
    let optional = Validity::from_parts(&[2][..], mask);
    assert_eq!(first::<Nullable, SliceBuffer>(optional), Some(Some(2)));
}

type Pairs<B> = Validity<Flatten<Validity<<B as BufferStorage>::For<i32>, B>, 2>, B>;

fn pairs<B: BufferStorage>(
    values: B::For<i32>,
    child_bits: B::For<u8>,
    parent_bits: B::For<u8>,
) -> Pairs<B> {
    let child_mask = Bitmap::<B>::from_parts(child_bits, values.len(), 7);
    let child = Validity::from_parts(values, child_mask);
    let groups = Flatten::from_parts(child);
    let parent_mask = Bitmap::<B>::from_parts(parent_bits, groups.len(), 1);
    Validity::from_parts(groups, parent_mask)
}

#[test]
fn nested_storage_round_trip() {
    let values = Allocation(Box::new([1, 2, 3, 4, 5, 6]));
    let data = values.0.as_ptr();
    let stored = pairs::<Opaque>(
        values,
        Allocation(Box::new([0x80, 0x1e])),
        Allocation(Box::new([0b1010])),
    );
    assert_eq!(stored.len(), 3);
    let (groups, parent) = stored.as_parts();
    let (values, child) = groups.as_child().as_parts();
    assert_eq!(values.0.as_ptr(), data);
    let child = child.unwrap();
    assert_eq!(child.bit_offset(), 7);
    assert_eq!(child.as_buffer().len(), 2);
    assert_eq!(parent.unwrap().bit_offset(), 1);

    let (groups, parent) = stored.into_parts();
    let (values, child) = groups.into_parts().into_parts();
    assert_eq!(values.0.as_ptr(), data);
    let (child, bits, offset) = child.unwrap().into_parts();
    assert_eq!((bits, offset), (6, 7));
    let (parent, bits, offset) = parent.unwrap().into_parts();
    assert_eq!((bits, offset), (3, 1));
    let rows = pairs::<SliceBuffer>(&values.0, &child.0, &parent.0);
    assert_eq!(rows.owned(0), Some(Some([Some(1), None])));
    assert_eq!(rows.owned(1), Some(None));
    assert_eq!(rows.owned(2), Some(Some([Some(5), Some(6)])));
    assert_eq!(rows.owned(3), None);
}

#[test]
fn invalid_shapes_are_rejected_without_reading_values() {
    for offset in [7, usize::MAX] {
        let result = Bitmap::<Opaque>::try_from_parts(Allocation(Box::new([0])), 2, offset);
        assert_eq!(
            result.unwrap_err(),
            BitmapError::OutOfBounds {
                offset,
                bits: 2,
                bytes: 1
            }
        );
    }
    let mask = Bitmap::<Opaque>::try_from_parts(Allocation(Box::new([0])), 1, 7).unwrap();
    let result = Validity::try_from_parts(Allocation(Box::new([1, 2])), mask);
    assert_eq!(
        result.unwrap_err(),
        ValidityError::LengthMismatch {
            collection: 2,
            bitmap: 1
        }
    );
    let result = Flatten::<_, 2>::try_from_parts(Allocation(Box::new([1, 2, 3])));
    assert_eq!(
        result.unwrap_err(),
        FlattenError::NotMultiple { len: 3, n: 2 }
    );
}

#[test]
fn values_and_validity_can_be_read_independently() {
    let opaque = Validity::<_, Opaque>::from_collection(Allocation(Box::<[i32]>::default()));
    assert!(opaque.is_empty());
    assert!(opaque.as_parts().1.is_none());

    let bits = Bitmap::<SliceBuffer>::from_parts(&[1], 2, 0);
    let rows = Validity::from_parts(Allocation(Box::new([3, 4])), bits);
    assert_eq!(rows.null_count(), 1);

    let bits = Bitmap::<Opaque>::from_parts(Allocation(Box::new([1])), 2, 0);
    let rows = Validity::from_parts(vec![3, 4], bits);
    assert_eq!(rows.child_ref(), &[3, 4]);
}

/// A readable collection whose reported length differs from its borrowed slice.
#[derive(Debug)]
struct MisreportedLen<T>(Vec<T>, usize);

impl<T> Length for MisreportedLen<T> {
    fn len(&self) -> usize {
        self.1
    }
}

impl<T> std::borrow::Borrow<[T]> for MisreportedLen<T> {
    fn borrow(&self) -> &[T] {
        &self.0
    }
}

impl<T: FixedSize> Collection for MisreportedLen<T> {
    type Owned = T;
    type View<'a> = <Vec<T> as Collection>::View<'a>;
    type OwnedRange<'a> = <Vec<T> as Collection>::OwnedRange<'a>;
    type Iter<'a> = <Vec<T> as Collection>::Iter<'a>;
    type IntoIter = <Vec<T> as Collection>::IntoIter;

    fn view(&self, index: usize) -> Option<Self::View<'_>> {
        self.0.view(index)
    }

    fn iter_owned_range(&self, range: std::ops::Range<usize>) -> Self::OwnedRange<'_> {
        self.0.iter_owned_range(range)
    }

    fn iter_views(&self) -> Self::Iter<'_> {
        self.0.iter_views()
    }

    fn into_iter_owned(self) -> Self::IntoIter {
        self.0.into_iter_owned()
    }
}

#[derive(Default)]
struct Readable;

impl narrow::buffer::Buffer for Readable {
    type Alloc = ();
    type For<T: FixedSize> = MisreportedLen<T>;
}

#[test]
fn readable_bitmap_checks_the_borrowed_slice_length() {
    type Bits = Bitmap<Readable>;
    let short = || MisreportedLen(vec![0], usize::MAX);
    let error = Bits::try_from_parts_recover(short(), 2, 7).unwrap_err();
    assert_eq!(
        error.kind(),
        BitmapError::OutOfBounds {
            offset: 7,
            bits: 2,
            bytes: 1
        }
    );
    let (raw, _, _) = error.into_parts();
    assert_eq!(raw.0, [0]);
    assert_eq!(
        Bits::try_from_parts(short(), 2, 7).unwrap_err(),
        BitmapError::OutOfBounds {
            offset: 7,
            bits: 2,
            bytes: 1
        }
    );
    assert!(std::panic::catch_unwind(|| Bits::from_parts(short(), 2, 7)).is_err());

    let full = || MisreportedLen(vec![0x80], 0);
    assert_eq!(
        Bits::try_from_parts(full(), 1, 7).unwrap().owned(0),
        Some(true)
    );
    assert_eq!(Bits::from_parts(full(), 1, 7).owned(0), Some(true));
}
