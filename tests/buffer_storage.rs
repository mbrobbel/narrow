//! Assemble the same nullable pairs over opaque allocations and readable slices.

use narrow::{
    bitmap::{Bitmap, BitmapError, ValidityBitmap},
    buffer::{BufferStorage, SliceBuffer},
    collection::{
        ChildRef, Collection,
        flatten::{Flatten, FlattenError},
    },
    fixed_size::FixedSize,
    length::Length,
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
