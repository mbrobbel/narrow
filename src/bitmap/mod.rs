//! A collection of bits.

mod packed;
mod unpacked;
mod validity;

pub use unpacked::BitmapIter;
pub use validity::ValidityBitmap;

use core::{
    borrow::{Borrow, BorrowMut},
    fmt::{self, Debug},
    iter,
    ops::Range,
};

use packed::BitPackedExt;

use crate::{
    buffer::{Buffer, BufferRef, BufferStorage, EmptyBuffer, VecBuffer},
    collection::{
        Collection, CollectionAlloc, CollectionAllocIn, CollectionRealloc, TryReserveError,
    },
    length::Length,
};

/// Returns the number of bytes required to store the given number of bits.
#[inline]
pub(crate) const fn bytes_for_bits(bits: usize) -> usize {
    bits.div_ceil(8)
}

/// Number of bytes [`Bitmap::any_bit`] combines before testing them.
const ANY_BIT_BLOCK: usize = 64;

/// The bytes holding a non-empty bitmap's logical bits.
struct ByteSpan<'a> {
    /// The first byte with a mask selecting its logical bits. For a bitmap
    /// within a single byte the mask covers both ends.
    head: (u8, u8),
    /// The bytes between the first and the last, all of whose bits are
    /// logical.
    body: &'a [u8],
    /// The last byte with a mask selecting its logical bits, if it is not the
    /// first byte.
    tail: Option<(u8, u8)>,
}

impl ByteSpan<'_> {
    /// Returns the masked first and last bytes.
    fn ends(&self) -> impl Iterator<Item = (u8, u8)> {
        iter::once(self.head).chain(self.tail)
    }
}

/// Error returned by [`Bitmap::try_from_parts`].
///
/// Raw byte buffers carry no logical length or offset themselves. Validating
/// those metadata at construction lets every safe bitmap operation assume its
/// requested bit range is present.
///
/// # Examples
///
/// ```
/// use narrow::bitmap::{Bitmap, BitmapError};
///
/// let error = Bitmap::<narrow::buffer::VecBuffer>::try_from_parts(vec![0_u8], 2, 7)
///     .unwrap_err();
/// assert_eq!(error, BitmapError::OutOfBounds { offset: 7, bits: 2, bytes: 1 });
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitmapError {
    /// The requested number of `bits` at `offset` does not fit in a buffer of
    /// `bytes` bytes.
    OutOfBounds {
        /// The requested bit offset into the buffer.
        offset: usize,
        /// The requested number of bits.
        bits: usize,
        /// The number of bytes in the provided buffer.
        bytes: usize,
    },
}

impl fmt::Display for BitmapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::OutOfBounds {
                offset,
                bits,
                bytes,
            } => write!(
                f,
                "offset ({offset}) + bits ({bits}) exceeds buffer capacity ({bytes} bytes)"
            ),
        }
    }
}

impl core::error::Error for BitmapError {}

/// A failed [`Bitmap::try_from_parts_recover`] conversion that retains the byte buffer.
pub struct FromPartsError<B> {
    kind: BitmapError,
    buffer: B,
}

impl<B> FromPartsError<B> {
    /// Returns the reason the bitmap could not be constructed.
    #[must_use]
    pub fn kind(&self) -> BitmapError {
        self.kind
    }

    /// Returns the original byte buffer, number of bits and bit offset.
    #[must_use]
    pub fn into_parts(self) -> (B, usize, usize) {
        let BitmapError::OutOfBounds { bits, offset, .. } = self.kind;
        (self.buffer, bits, offset)
    }
}

impl<B> Debug for FromPartsError<B> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Debug::fmt(&self.kind, f)
    }
}

impl<B> fmt::Display for FromPartsError<B> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.kind, f)
    }
}

impl<B> core::error::Error for FromPartsError<B> {}

/// A collection of bits.
///
/// The bits are stored LSB-first in the bytes of a buffer. Constructing a
/// bitmap and inspecting its range require only [`BufferStorage`]. Reading
/// the bits requires a [`Buffer`].
///
/// A panicking extension leaves its committed prefix visible. The next
/// extension overwrites any uncommitted bits.
///
/// Arrow stores booleans and validity as packed bits. Keeping the logical bit
/// offset alongside the bytes also permits a view to start at a non-byte
/// boundary without changing the physical representation:
///
/// ```text
/// buffer bits: [padding | logical bits | padding]
///                       ^ offset       ^ offset + length
/// ```
///
/// # Examples
///
/// ```
/// use narrow::bitmap::Bitmap;
///
/// let bitmap = [true, false, true].into_iter().collect::<Bitmap>();
/// assert_eq!(bitmap.into_iter().collect::<Vec<_>>(), [true, false, true]);
/// ```
pub struct Bitmap<Storage: BufferStorage = VecBuffer> {
    /// The bits of the bitmap are stored in this buffer of bytes.
    ///
    /// Invariant: the buffer stores at least `bytes_for_bits(offset + bits)`
    /// bytes. Padding bits and bytes beyond the logical end are unspecified
    /// and overwritten by extensions.
    buffer: Storage::For<u8>,

    /// The number of bits stored in the bitmap.
    bits: usize,

    /// An offset (in number of bits) in the buffer. This enables zero-copy
    /// slicing of the bitmap on non-byte boundaries.
    offset: usize,
}

impl<Storage: Buffer> BufferRef for Bitmap<Storage> {
    type Buffer = Storage::For<u8>;

    fn buffer_ref(&self) -> &Self::Buffer {
        self.as_buffer()
    }
}

impl<Storage: BufferStorage<For<u8>: Debug>> Debug for Bitmap<Storage> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Bitmap")
            .field("buffer", &self.buffer)
            .field("bits", &self.bits)
            .field("offset", &self.offset)
            .finish()
    }
}

impl<Storage: BufferStorage> Bitmap<Storage> {
    /// Constructs a [`Bitmap`] from its raw parts: a byte `buffer`, the number
    /// of `bits` it stores, and a bit `offset` into the buffer.
    /// Use [`Self::try_from_parts_recover`] to keep the buffer on failure.
    ///
    /// # Errors
    ///
    /// Returns a [`BitmapError`] if `offset + bits` overflows or the range
    /// extends beyond the bytes reported by [`BufferStorage::buffer_len`].
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::bitmap::Bitmap;
    ///
    /// let bitmap = Bitmap::<narrow::buffer::VecBuffer>::try_from_parts(
    ///     vec![0b0000_0110], 2, 1,
    /// ).unwrap();
    /// assert_eq!(bitmap.into_iter().collect::<Vec<_>>(), [true, true]);
    /// ```
    pub fn try_from_parts(
        buffer: Storage::For<u8>,
        bits: usize,
        offset: usize,
    ) -> Result<Self, BitmapError> {
        match Self::checked_parts(buffer, bits, offset) {
            Ok(bitmap) => Ok(bitmap),
            Err((error, _)) => Err(error),
        }
    }

    /// Like [`Self::try_from_parts`], retaining the original buffer on failure.
    ///
    /// # Errors
    ///
    /// Returns a [`FromPartsError`] if the bit range overflows or extends
    /// beyond the available bytes.
    ///
    /// ```
    /// use narrow::{bitmap::Bitmap, buffer::VecBuffer};
    ///
    /// let error = Bitmap::<VecBuffer>::try_from_parts_recover(vec![0b1010_0000], 3, 6)
    ///     .unwrap_err();
    /// let (bytes, bits, offset) = error.into_parts();
    /// assert_eq!(offset, 6);
    /// let bitmap = Bitmap::<VecBuffer>::try_from_parts_recover(bytes, bits, 5).unwrap();
    /// assert_eq!(bitmap.into_iter().collect::<Vec<_>>(), [true, false, true]);
    /// ```
    pub fn try_from_parts_recover(
        buffer: Storage::For<u8>,
        bits: usize,
        offset: usize,
    ) -> Result<Self, FromPartsError<Storage::For<u8>>> {
        Self::checked_parts(buffer, bits, offset).map_err(|(kind, original)| FromPartsError {
            kind,
            buffer: original,
        })
    }

    fn checked_parts(
        buffer: Storage::For<u8>,
        bits: usize,
        offset: usize,
    ) -> Result<Self, (BitmapError, Storage::For<u8>)> {
        let bytes = Storage::buffer_len::<u8>(&buffer);
        let capacity = bytes.saturating_mul(8);
        match offset.checked_add(bits) {
            Some(required) if required <= capacity => Ok(Self {
                buffer,
                bits,
                offset,
            }),
            _ => Err((
                BitmapError::OutOfBounds {
                    offset,
                    bits,
                    bytes,
                },
                buffer,
            )),
        }
    }

    /// Constructs a [`Bitmap`] from its raw parts, panicking instead of
    /// returning a [`BitmapError`].
    ///
    /// This is [`Bitmap::try_from_parts`] without the `Result`, for callers
    /// that know their parts are valid.
    ///
    /// # Panics
    ///
    /// Panics if `offset + bits` overflows or the range extends beyond
    /// the bytes reported by [`BufferStorage::buffer_len`].
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::{bitmap::Bitmap, buffer::SliceBuffer};
    ///
    /// let bytes = [0b0000_0110];
    /// let bitmap = Bitmap::<SliceBuffer>::from_parts(&bytes, 2, 1);
    /// assert_eq!(bitmap.into_iter().collect::<Vec<_>>(), [true, true]);
    /// ```
    #[must_use]
    pub fn from_parts(buffer: Storage::For<u8>, bits: usize, offset: usize) -> Self {
        let capacity = Storage::buffer_len::<u8>(&buffer).saturating_mul(8);
        assert!(
            offset
                .checked_add(bits)
                .is_some_and(|required| required <= capacity),
            "bitmap bits out of bounds"
        );
        Self {
            buffer,
            bits,
            offset,
        }
    }

    /// Returns the bit offset into the backing byte buffer.
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::{bitmap::Bitmap, buffer::VecBuffer};
    ///
    /// let bitmap = Bitmap::<VecBuffer>::try_from_parts(vec![0], 2, 3).unwrap();
    /// assert_eq!(bitmap.bit_offset(), 3);
    /// ```
    #[must_use]
    pub fn bit_offset(&self) -> usize {
        self.offset
    }

    /// Returns the raw parts of this [`Bitmap`]: its byte buffer, the number of
    /// bits it stores, and the bit offset into the buffer.
    ///
    /// This is the inverse of [`Bitmap::try_from_parts`].
    ///
    /// # Examples
    ///
    /// ```
    /// use narrow::bitmap::Bitmap;
    ///
    /// let bitmap = Bitmap::<narrow::buffer::VecBuffer>::try_from_parts(
    ///     vec![0b0000_0110], 2, 1,
    /// ).unwrap();
    /// assert_eq!(bitmap.into_parts(), (vec![0b0000_0110], 2, 1));
    /// ```
    #[must_use]
    pub fn into_parts(self) -> (Storage::For<u8>, usize, usize) {
        (self.buffer, self.bits, self.offset)
    }

    /// Borrows the entire backing byte buffer, including any padding.
    ///
    /// Use [`Self::bit_offset`] and [`Length::len`] to locate the logical bits.
    /// If an extension trait also defines `as_buffer`, call its method with
    /// qualified syntax such as `MyTrait::as_buffer(&bitmap)`.
    #[must_use]
    pub fn as_buffer(&self) -> &Storage::For<u8> {
        &self.buffer
    }
}

impl<Storage: Buffer> Bitmap<Storage> {
    /// Returns the bytes holding this bitmap's logical bits, or [`None`] when
    /// it is empty.
    fn byte_span(&self) -> Option<ByteSpan<'_>> {
        if self.bits == 0 {
            return None;
        }

        let end = self.offset.strict_add(self.bits);
        let end_bit = end.rem_euclid(8);
        let buffer = self.buffer.borrow();
        let bytes = &buffer[self.offset.strict_div(8)..end.div_ceil(8)];
        let leading_mask = u8::MAX << self.offset.rem_euclid(8);
        let trailing_mask = if end_bit == 0 {
            u8::MAX
        } else {
            (1_u8 << end_bit).strict_sub(1)
        };

        Some(match *bytes {
            [byte] => ByteSpan {
                head: (byte, leading_mask & trailing_mask),
                body: &[],
                tail: None,
            },
            [first, ref body @ .., last] => ByteSpan {
                head: (first, leading_mask),
                body,
                tail: Some((last, trailing_mask)),
            },
            [] => unreachable!("a non-empty bitmap spans at least one byte"),
        })
    }

    /// Counts set bits, excluding padding outside this [`Bitmap`].
    #[must_use]
    fn count_ones(&self) -> usize {
        self.byte_span().map_or(0, |span| {
            let ends = span
                .ends()
                .map(|(byte, mask)| {
                    usize::try_from((byte & mask).count_ones()).expect("u8 popcount fits in usize")
                })
                .sum::<usize>();
            let (words, remainder) = span.body.as_chunks::<8>();

            // Each sum is bounded by the logical bit length. Ordinary sums allow
            // the compiler to vectorize the unmasked interior.
            let word_count: usize = words
                .iter()
                .map(|word| {
                    usize::try_from(u64::from_ne_bytes(*word).count_ones())
                        .expect("u64 popcount fits in usize")
                })
                .sum();
            let remainder_count: usize = remainder
                .iter()
                .map(|byte| usize::try_from(byte.count_ones()).expect("u8 popcount fits in usize"))
                .sum();
            ends.strict_add(word_count).strict_add(remainder_count)
        })
    }

    /// Returns whether any logical bit equals `value`, stopping at the first
    /// block of bytes that contains one.
    fn any_bit(&self, value: bool) -> bool {
        // Flipping all bits turns a search for unset bits into one for set bits.
        let flip = if value { 0 } else { u8::MAX };
        self.byte_span().is_some_and(|span| {
            span.ends().any(|(byte, mask)| (byte ^ flip) & mask != 0) || {
                let flip_word = u64::from_ne_bytes([flip; 8]);
                let (blocks, remainder) = span.body.as_chunks::<ANY_BIT_BLOCK>();
                // Combine a block branch-free so it vectorizes, then branch once
                // per block.
                blocks.iter().any(|block| {
                    block
                        .as_chunks::<8>()
                        .0
                        .iter()
                        .fold(0, |any, word| any | (u64::from_ne_bytes(*word) ^ flip_word))
                        != 0
                }) || remainder.iter().any(|byte| byte ^ flip != 0)
            }
        })
    }

    /// Returns whether any logical bit is set.
    pub(crate) fn any_set(&self) -> bool {
        self.any_bit(true)
    }

    /// Returns whether any logical bit is unset.
    pub(crate) fn any_unset(&self) -> bool {
        self.any_bit(false)
    }

    /// Returns the bit index for the element at the provided index.
    /// See [`Bitmap::byte_index`].
    #[inline]
    fn bit_index(&self, index: usize) -> usize {
        (self.offset.strict_add(index)).rem_euclid(8)
    }

    /// Returns the byte index for the element at the provided index.
    /// See [`Bitmap::bit_index`].
    ///
    /// # Panics
    ///
    /// This function panics on overflow of the index and offset addition.
    #[inline]
    fn byte_index(&self, index: usize) -> usize {
        self.leading_bits().strict_add(index).strict_div(8)
    }

    /// Returns the number of leading padding bits in the first byte(s) of the
    /// buffer that contain no meaningful bits. These bits should be ignored
    /// when inspecting the raw byte buffer.
    #[inline]
    fn leading_bits(&self) -> usize {
        self.offset
    }

    /// Returns the number of trailing padding bits in the last byte of the
    /// buffer that contain no meaningful bits. These bits should be ignored when
    /// inspecting the raw byte buffer.
    #[inline]
    fn trailing_bits(&self) -> usize {
        let trailing_bits = self.bit_index(self.bits);
        if trailing_bits == 0 {
            0
        } else {
            8_usize.strict_sub(trailing_bits)
        }
    }
}

impl<Storage: BufferStorage<For<u8>: Copy>> Copy for Bitmap<Storage> {}

impl<Storage: BufferStorage<For<u8>: Clone>> Clone for Bitmap<Storage> {
    fn clone(&self) -> Self {
        Self {
            buffer: self.buffer.clone(),
            bits: self.bits,
            offset: self.offset,
        }
    }
}

impl<Storage: EmptyBuffer<For<u8>: Default>> Default for Bitmap<Storage> {
    fn default() -> Self {
        Self {
            buffer: Default::default(),
            bits: 0,
            offset: 0,
        }
    }
}

impl<Storage: BufferStorage> Length for Bitmap<Storage> {
    fn len(&self) -> usize {
        self.bits
    }
}

/// Builds a [`Bitmap`] from bits that arrive one at a time.
///
/// Bits are packed into a 64-bit word that the compiler can keep in a
/// register, and the buffer is only touched once per word. This is much
/// cheaper than extending a bitmap bit by bit from within another loop.
pub(crate) struct BitmapBuilder<Storage: Buffer> {
    /// The packed bytes of all complete words.
    buffer: Storage::For<u8>,
    /// The pending bits, LSB first.
    word: u64,
    /// The number of pending bits in `word`.
    pending: u32,
}

impl<Storage: Buffer<For<u8>: CollectionRealloc>> BitmapBuilder<Storage> {
    /// Starts an empty builder with room for at least `bits` bits, allocated
    /// with `alloc`.
    ///
    /// The builder allocates its own buffer: [`BitmapBuilder::finish`] derives
    /// the bitmap's length from the buffer's length, so the buffer must only
    /// hold bytes written by the builder.
    pub(crate) fn with_capacity_in(
        bits: usize,
        alloc: <Storage::For<u8> as CollectionAllocIn>::Alloc,
    ) -> Self {
        Self {
            buffer: Storage::For::<u8>::with_capacity_in(bytes_for_bits(bits), alloc),
            word: 0,
            pending: 0,
        }
    }

    /// Appends one bit.
    #[inline]
    pub(crate) fn push(&mut self, value: bool) {
        self.word |= u64::from(value) << self.pending;
        self.pending = self.pending.strict_add(1);
        if self.pending == u64::BITS {
            self.buffer.extend(self.word.to_le_bytes());
            self.word = 0;
            self.pending = 0;
        }
    }

    /// Flushes the pending bits and returns the bitmap.
    pub(crate) fn finish(mut self) -> Bitmap<Storage> {
        let pending = usize::try_from(self.pending).expect("bit count fits in usize");
        self.buffer.extend(
            self.word
                .to_le_bytes()
                .into_iter()
                .take(bytes_for_bits(pending)),
        );
        let full_bits = self
            .buffer
            .borrow()
            .len()
            .strict_sub(bytes_for_bits(pending))
            .strict_mul(8);
        Bitmap {
            buffer: self.buffer,
            bits: full_bits.strict_add(pending),
            offset: 0,
        }
    }
}

impl<Storage: Buffer<For<u8>: BorrowMut<[u8]>>> Bitmap<Storage> {
    /// Fills the partial byte and overwrites spare bytes after the logical end.
    /// The caller appends any remaining bytes before committing the packed bits.
    #[inline]
    fn pack_remaining<I, T>(&mut self, iter: I) -> packed::BitPacked<I, T>
    where
        I: Iterator<Item = T>,
        T: Borrow<bool>,
    {
        // Fuse to prevent a resumable iterator from writing at positions
        // beyond the first `None`.
        let mut items = iter.fuse().peekable();

        // Fill remaining bits in the byte at the logical end of the bitmap,
        // committing the bit count per item: a panicking iterator must not
        // leave bits in the buffer that are not accounted for by the bit
        // count, because a subsequent extension could otherwise expose them.
        let bit_index = self.bit_index(self.bits);
        if bit_index != 0 && items.peek().is_some() {
            let byte_index = self.byte_index(self.bits);
            if let Some(byte) = self.buffer.borrow_mut().get_mut(byte_index) {
                (bit_index..8)
                    .zip(items.by_ref())
                    .for_each(|(index, next)| {
                        // Clear the bit before setting it: bits beyond the
                        // logical end of the bitmap are unspecified.
                        *byte = (*byte & !(1 << index)) | (u8::from(*next.borrow()) << index);
                        self.bits = self.bits.strict_add(1);
                    });
            }
        }

        // Use bit packed iterator for the remainder. The bit count is
        // committed only when the extension completes; a panic leaves the
        // written bytes beyond the logical end to be overwritten later.
        let mut packed = packed::BitPacked::new(items);
        // An empty extension must not trigger a copy-on-write borrow.
        if !packed.has_more() {
            return packed;
        }

        let index = self.byte_index(self.bits);
        self.buffer
            .borrow_mut()
            .get_mut(index..)
            .unwrap_or_default()
            .iter_mut()
            .zip(packed.by_ref())
            .for_each(|(byte, value)| *byte = value);
        packed
    }
}

impl<T: Borrow<bool>, Storage: Buffer<For<u8>: BorrowMut<[u8]> + CollectionRealloc>> Extend<T>
    for Bitmap<Storage>
{
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        let mut packed = self.pack_remaining(iter.into_iter());
        if packed.has_more() {
            self.buffer.extend(packed.by_ref());
        }
        // Drop the source before committing: its destructor may panic.
        let packed_bits = packed.bits();
        drop(packed);
        self.bits = self.bits.strict_add(packed_bits);
    }
}

impl<T: Borrow<bool>, Storage: Buffer<For<u8>: CollectionAlloc>> FromIterator<T>
    for Bitmap<Storage>
{
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut packed = iter.into_iter().bit_packed();
        let buffer = packed.by_ref().collect();
        Self {
            buffer,
            bits: packed.bits(),
            offset: 0,
        }
    }
}

impl<Storage: Buffer> Collection for Bitmap<Storage> {
    type View<'collection>
        = bool
    where
        Self: 'collection;

    type Owned = bool;

    fn view(&self, index: usize) -> Option<Self::View<'_>> {
        (index < self.len())
            .then(|| self.buffer.borrow().view(self.byte_index(index)))
            .flatten()
            .map(|byte| byte & (1 << self.bit_index(index)) != 0)
    }

    type OwnedRange<'collection>
        = BitmapIter<&'collection [u8]>
    where
        Self: 'collection;

    #[inline]
    fn iter_owned_range(&self, range: Range<usize>) -> Self::OwnedRange<'_> {
        self.iter_range(range)
    }

    type Iter<'collection>
        = <&'collection Self as IntoIterator>::IntoIter
    where
        Self: 'collection;

    fn iter_views(&self) -> Self::Iter<'_> {
        <&Self as IntoIterator>::into_iter(self)
    }

    type IntoIter = <Self as IntoIterator>::IntoIter;

    fn into_iter_owned(self) -> Self::IntoIter {
        <Self as IntoIterator>::into_iter(self)
    }
}

impl<Storage: Buffer<For<u8>: CollectionAllocIn>> CollectionAllocIn for Bitmap<Storage> {
    type Alloc = <Storage::For<u8> as CollectionAllocIn>::Alloc;

    fn with_capacity_in(capacity: usize, alloc: Self::Alloc) -> Self {
        Self {
            buffer: Storage::For::<u8>::with_capacity_in(bytes_for_bits(capacity), alloc),
            bits: 0,
            offset: 0,
        }
    }

    fn from_iter_in<I: IntoIterator<Item = Self::Owned>>(iter: I, alloc: Self::Alloc) -> Self {
        let mut packed = iter.into_iter().bit_packed();
        let buffer = Storage::For::<u8>::from_iter_in(packed.by_ref(), alloc);
        Self {
            buffer,
            bits: packed.bits(),
            offset: 0,
        }
    }

    fn try_with_capacity_in(capacity: usize, alloc: Self::Alloc) -> Result<Self, TryReserveError> {
        Storage::For::<u8>::try_with_capacity_in(bytes_for_bits(capacity), alloc).map(|buffer| {
            Self {
                buffer,
                bits: 0,
                offset: 0,
            }
        })
    }

    fn try_from_iter_in<I: IntoIterator<Item = Self::Owned>>(
        iter: I,
        alloc: Self::Alloc,
    ) -> Result<Self, TryReserveError> {
        let mut packed = iter.into_iter().bit_packed();
        let buffer = Storage::For::<u8>::try_from_iter_in(packed.by_ref(), alloc)?;
        Ok(Self {
            buffer,
            bits: packed.bits(),
            offset: 0,
        })
    }
}

impl<Storage: Buffer<For<u8>: CollectionAllocIn>> Bitmap<Storage> {
    /// Constructs a bitmap containing `bits` set bits using `alloc`.
    pub(crate) fn all_set_in(
        bits: usize,
        alloc: <Storage::For<u8> as CollectionAllocIn>::Alloc,
    ) -> Self {
        Self {
            buffer: Storage::For::<u8>::from_iter_in(Self::all_set_bytes(bits), alloc),
            bits,
            offset: 0,
        }
    }

    /// Tries to construct a bitmap containing `bits` set bits using `alloc`.
    pub(crate) fn try_all_set_in(
        bits: usize,
        alloc: <Storage::For<u8> as CollectionAllocIn>::Alloc,
    ) -> Result<Self, TryReserveError> {
        let buffer = Storage::For::<u8>::try_from_iter_in(Self::all_set_bytes(bits), alloc)?;
        Ok(Self {
            buffer,
            bits,
            offset: 0,
        })
    }

    /// Returns full set bytes followed by a masked partial byte.
    fn all_set_bytes(bits: usize) -> impl Iterator<Item = u8> {
        let full_bytes = bits.strict_div(8);
        let tail_bits = bits.rem_euclid(8);
        let tail = (tail_bits != 0).then(|| (1_u8 << tail_bits).strict_sub(1));
        iter::repeat_n(u8::MAX, full_bytes).chain(tail)
    }
}

impl<Storage: Buffer<For<u8>: BorrowMut<[u8]> + CollectionRealloc>> CollectionRealloc
    for Bitmap<Storage>
{
    fn allocator(&self) -> Self::Alloc {
        self.buffer.allocator()
    }

    fn try_reserve(&mut self, additional: usize) -> Result<(), TryReserveError> {
        if let Some(bits) = additional.checked_sub(self.trailing_bits()) {
            self.buffer.try_reserve(bytes_for_bits(bits))?;
        }
        Ok(())
    }

    #[inline]
    fn try_extend<I: IntoIterator<Item = Self::Owned>>(
        &mut self,
        iter: I,
    ) -> Result<(), TryReserveError> {
        let original_bits = self.bits;
        let mut packed = self.pack_remaining(iter.into_iter());
        let extended = if packed.has_more() {
            self.buffer.try_extend(packed.by_ref())
        } else {
            Ok(())
        };
        // Drop the source before committing: its destructor may panic.
        let packed_bits = packed.bits();
        drop(packed);
        if let Err(error) = extended {
            self.bits = original_bits;
            return Err(error);
        }
        self.bits = self.bits.strict_add(packed_bits);
        Ok(())
    }

    fn reserve(&mut self, additional: usize) {
        if let Some(bits) = additional.checked_sub(self.trailing_bits()) {
            self.buffer.reserve(bytes_for_bits(bits));
        }
    }

    fn truncate(&mut self, len: usize) {
        if len < self.bits {
            // Bits beyond the logical end are unspecified; a subsequent
            // extension overwrites them (see the buffer invariant).
            self.bits = len;
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::alloc::Global;

    use crate::buffer::SliceBuffer;
    use alloc::vec::Vec;

    use super::*;

    #[test]
    fn bytes_for_bits_does_not_saturate_before_rounding() {
        assert_eq!(bytes_for_bits(usize::MAX), usize::MAX / 8 + 1);
    }

    #[test]
    fn from_iter() {
        let input = [true, false, true, true];
        let bitmap = Bitmap::<VecBuffer>::from_iter(input);
        assert_eq!(
            input,
            IntoIterator::into_iter(bitmap)
                .collect::<Vec<_>>()
                .as_slice()
        );
    }

    #[test]
    fn from_iter_stops_at_first_none() {
        let input = [Some(true), None, Some(true), Some(true)];
        let mut source = input.into_iter();
        let bitmap = Bitmap::<VecBuffer>::from_iter(iter::from_fn(move || source.next().flatten()));
        assert_eq!(bitmap.len(), 1);
        assert_eq!(bitmap.iter_views().collect::<Vec<_>>(), [true]);
    }

    #[test]
    fn extend() {
        let mut bitmap = Bitmap::<VecBuffer>::from_iter([true]);
        assert_eq!(bitmap.buffer, &[0b0000_0001]);
        bitmap.extend([true]);
        assert_eq!(bitmap.buffer, &[0b0000_0011]);
    }

    #[test]
    fn extend_within_byte() {
        let input = [true, false, true, true];
        let mut bitmap = Bitmap::<VecBuffer>::from_iter(input);
        assert_eq!(bitmap.len(), 4);
        assert_eq!(bitmap.buffer.len(), 1);
        assert_eq!(bitmap.buffer.as_slice(), &[0b0000_1101]);

        bitmap.extend([true, false, false]);
        assert_eq!(bitmap.len(), 7);
        assert_eq!(bitmap.buffer.len(), 1);
        assert_eq!(bitmap.buffer.as_slice(), &[0b0001_1101]);

        bitmap.extend([true]);
        assert_eq!(bitmap.len(), 8);
        assert_eq!(bitmap.buffer.len(), 1);
        assert_eq!(bitmap.buffer.as_slice(), &[0b1001_1101]);
    }

    #[test]
    fn extend_within_byte_with_offset() {
        let input = [true, false, true, true];
        let mut bitmap = Bitmap::<VecBuffer>::from_iter(input);
        bitmap.offset = 2;
        bitmap.bits = 2;
        assert_eq!(bitmap.len(), 2);
        assert_eq!(bitmap.buffer.len(), 1);
        assert_eq!(bitmap.buffer.as_slice(), &[0b0000_1101]);

        bitmap.extend([true, false, false, true, true, true]);
        assert_eq!(bitmap.len(), 8);
        assert_eq!(bitmap.buffer.len(), 2);
        assert_eq!(bitmap.buffer.as_slice(), &[0b1001_1101, 0b0000_0011]);
    }

    #[test]
    fn extend_across_next_byte() {
        let input = [true; 8];
        let mut bitmap = Bitmap::<VecBuffer>::from_iter(input);
        assert_eq!(bitmap.len(), 8);
        assert_eq!(bitmap.buffer.len(), 1);
        assert_eq!(bitmap.buffer.as_slice(), &[0b1111_1111]);

        bitmap.extend([true]);
        assert_eq!(bitmap.len(), 9);
        assert_eq!(bitmap.buffer.len(), 2);
        assert_eq!(bitmap.buffer.as_slice(), &[0b1111_1111, 0b0000_0001]);
    }

    #[test]
    fn slice_buffer() {
        let slice = &[0b1010_0000];
        let bitmap: Bitmap<SliceBuffer> = Bitmap {
            buffer: slice,
            bits: 3,
            offset: 4,
        };
        assert_eq!(bitmap.len(), 3);
        assert_eq!(bitmap.leading_bits(), 4);
        assert_eq!(bitmap.trailing_bits(), 1);
        assert_eq!(bitmap.view(0), Some(false));
        assert_eq!(bitmap.view(1), Some(true));
        assert_eq!(bitmap.view(2), Some(false));
        assert_eq!(bitmap.view(3), None);
        assert_eq!(bitmap.iter_views().filter(|x| !*x).count(), 2);
        assert_eq!(bitmap.iter_views().filter(|x| *x).count(), 1);
        assert_eq!(
            IntoIterator::into_iter(bitmap).collect::<Vec<_>>(),
            [false, true, false]
        );
    }

    #[test]
    fn alloc() {
        let bitmap = Bitmap::<VecBuffer>::with_capacity(15);
        assert_eq!(bitmap.buffer.capacity(), 2);
    }

    #[test]
    fn extend_panic_safety() {
        extern crate std;
        use std::panic::{AssertUnwindSafe, catch_unwind};

        let mut bitmap = Bitmap::<VecBuffer>::from_iter([true]);
        assert!(
            catch_unwind(AssertUnwindSafe(|| {
                bitmap
                    .extend(core::iter::once(true).chain(core::iter::once_with(|| panic!("boom"))));
            }))
            .is_err()
        );

        // The item yielded before the panic is committed.
        assert_eq!(bitmap.len(), 2);
        assert_eq!(bitmap.view(1), Some(true));

        // A subsequent extension observes a consistent state.
        bitmap.extend([false, true]);
        assert_eq!(bitmap.len(), 4);
        assert_eq!(
            bitmap.iter_views().collect::<Vec<_>>(),
            [true, true, false, true]
        );
    }

    #[test]
    fn extend_panic_on_source_drop_discards_packed_bits() {
        extern crate std;
        use std::panic::{AssertUnwindSafe, catch_unwind};

        /// Yields eight `true` items and panics when dropped.
        struct PanicOnDrop(usize);
        impl Iterator for PanicOnDrop {
            type Item = bool;
            fn next(&mut self) -> Option<bool> {
                (self.0 < 8).then(|| {
                    self.0 += 1;
                    true
                })
            }
        }

        // A fused source stays alive until the packed iterator is dropped.
        impl core::iter::FusedIterator for PanicOnDrop {}

        impl Drop for PanicOnDrop {
            fn drop(&mut self) {
                panic!("boom");
            }
        }

        let mut bitmap = Bitmap::<VecBuffer>::default();
        assert!(catch_unwind(AssertUnwindSafe(|| bitmap.extend(PanicOnDrop(0)))).is_err());
        assert_eq!(bitmap.len(), 0);
        assert_eq!(bitmap.buffer, [u8::MAX]);
        bitmap.extend([false, true]);
        assert_eq!(bitmap.buffer, [0b10]);

        let mut try_extended = Bitmap::<VecBuffer>::default();
        assert!(
            catch_unwind(AssertUnwindSafe(|| {
                try_extended
                    .try_extend(PanicOnDrop(0))
                    .expect("allocation succeeds");
            }))
            .is_err()
        );
        assert_eq!(try_extended.len(), 0);
        assert_eq!(try_extended.buffer, [u8::MAX]);
        try_extended
            .try_extend([false, true])
            .expect("allocation succeeds");
        assert_eq!(try_extended.buffer, [0b10]);
    }

    #[test]
    fn extend_panic_discards_uncommitted_packed_bits() {
        extern crate std;
        use std::panic::{AssertUnwindSafe, catch_unwind};

        let mut bitmap = Bitmap::<VecBuffer>::default();
        assert!(
            catch_unwind(AssertUnwindSafe(|| {
                // Panics after yielding 10 items: the interrupted extension
                // is not committed, the bytes it wrote are unspecified data
                // beyond the logical end of the bitmap.
                bitmap.extend(
                    (0..10)
                        .map(|i| i % 2 == 0)
                        .chain(core::iter::once_with(|| panic!("boom"))),
                );
            }))
            .is_err()
        );

        assert_eq!(bitmap.len(), 0);
        assert_eq!(bitmap.view(0), None);

        bitmap.extend([false, true, false]);
        assert_eq!(bitmap.len(), 3);
        assert_eq!(
            bitmap.iter_views().collect::<Vec<_>>(),
            [false, true, false]
        );
    }

    #[test]
    fn extend_non_fused_iterator() {
        /// Yields `Some(true)` again after the first `None`.
        struct Resumable(usize);
        impl Iterator for Resumable {
            type Item = bool;
            fn next(&mut self) -> Option<bool> {
                self.0 = self.0.strict_add(1);
                match self.0 {
                    1 => Some(false),
                    2 => None,
                    _ => Some(true),
                }
            }
        }

        let mut bitmap = Bitmap::<VecBuffer>::from_iter([true]);
        bitmap.extend(Resumable(0));
        assert_eq!(bitmap.len(), 2);
        assert_eq!(bitmap.iter_views().collect::<Vec<_>>(), [true, false]);
    }

    #[test]
    fn extend_clears_stale_bits() {
        // Stale bits beyond the bit count, as left behind by an interrupted
        // extension.
        let mut bitmap: Bitmap<VecBuffer> = Bitmap {
            buffer: alloc::vec![0b1111_1111],
            bits: 4,
            offset: 0,
        };
        bitmap.extend([false, true]);
        assert_eq!(bitmap.len(), 6);
        assert_eq!(bitmap.view(4), Some(false));
        assert_eq!(bitmap.view(5), Some(true));
        assert_eq!(bitmap.buffer.as_slice(), &[0b1110_1111]);
    }

    /// Packs `bits` one at a time, LSB first, with zeroed padding bits.
    fn packed_reference(bits: &[bool]) -> Vec<u8> {
        let mut bytes = alloc::vec![0_u8; bytes_for_bits(bits.len())];
        bits.iter()
            .enumerate()
            .filter(|&(_, &bit)| bit)
            .for_each(|(index, _)| bytes[index / 8] |= 1 << (index % 8));
        bytes
    }

    /// Bit patterns with lengths around byte boundaries.
    fn patterns() -> impl Iterator<Item = Vec<bool>> {
        (0..=41).flat_map(|len| {
            [
                (0..len).map(|index| index % 3 != 1).collect(),
                alloc::vec![true; len],
                alloc::vec![false; len],
            ]
        })
    }

    #[test]
    fn constructors_match_reference() {
        for bits in patterns() {
            let expected = (packed_reference(&bits), bits.len(), 0);
            // A filtered source has no exact size hint.
            let filtered = || bits.iter().copied().filter(|_| true);
            assert_eq!(Bitmap::<VecBuffer>::from_iter(&bits).into_parts(), expected);
            assert_eq!(
                Bitmap::<VecBuffer>::from_iter(filtered()).into_parts(),
                expected
            );
            assert_eq!(
                Bitmap::<VecBuffer>::from_iter_in(filtered(), Global).into_parts(),
                expected
            );
            assert_eq!(
                Bitmap::<VecBuffer>::try_from_iter_in(filtered(), Global)
                    .expect("allocation succeeds")
                    .into_parts(),
                expected
            );
        }
    }

    #[test]
    fn extensions_match_reference() {
        for bits in patterns() {
            for split in 0..=bits.len() {
                let (head, tail) = bits.split_at(split);
                let expected = (packed_reference(&bits), bits.len(), 0);

                let mut extended = Bitmap::<VecBuffer>::from_iter(head);
                extended.extend(tail.iter().copied().filter(|_| true));
                assert_eq!(extended.into_parts(), expected);

                let mut try_extended = Bitmap::<VecBuffer>::from_iter(head);
                try_extended
                    .try_extend(tail.iter().copied().filter(|_| true))
                    .expect("allocation succeeds");
                assert_eq!(try_extended.into_parts(), expected);

                // Overwrite set bytes beyond the logical end.
                let mut overwritten = Bitmap::<VecBuffer>::from_iter(head.iter().copied().chain(
                    iter::repeat_n(true, tail.len().next_multiple_of(8).saturating_add(8)),
                ));
                overwritten.truncate(split);
                overwritten.extend(tail);
                let (buffer, len, offset) = overwritten.into_parts();
                assert_eq!((len, offset), (bits.len(), 0));
                assert_eq!(
                    Bitmap::<VecBuffer>::try_from_parts(buffer, len, 0)
                        .expect("valid parts")
                        .iter_views()
                        .collect::<Vec<_>>(),
                    bits
                );
            }
        }
    }

    #[test]
    fn owned_range_uses_logical_bit_indices() {
        extern crate std;
        use std::panic::catch_unwind;

        let bitmap = Bitmap::<SliceBuffer>::from_parts(&[0b1000_0000, 0b0000_0010], 6, 5);
        let mut bits: BitmapIter<&[u8]> = bitmap.iter_owned_range(1..5);
        assert_eq!(bits.next_back(), Some(true));
        assert_eq!(bits.collect::<Vec<_>>(), [false, true, false]);
        assert_eq!(bitmap.iter_owned_range(6..6).next(), None);
        for range in [Range { start: 2, end: 1 }, 0..7, 7..7] {
            assert!(catch_unwind(|| bitmap.iter_owned_range(range)).is_err());
        }
    }

    #[test]
    fn into_iter_len() {
        let bitmap = Bitmap::<VecBuffer>::from_iter([true, false, true, true]);
        let mut iter = bitmap.into_iter_owned();
        let mut remaining = 4;
        assert_eq!(iter.len(), remaining);
        while iter.next().is_some() {
            remaining -= 1;
            assert_eq!(iter.len(), remaining);
        }
        assert_eq!(remaining, 0);
    }

    #[test]
    fn try_from_parts() {
        let bitmap = Bitmap::<VecBuffer>::try_from_parts(alloc::vec![0b0000_1101], 4, 0)
            .expect("valid parts");
        assert_eq!(bitmap.len(), 4);
        assert_eq!(bitmap.view(0), Some(true));
        assert_eq!(bitmap.view(1), Some(false));
        assert_eq!(bitmap.view(2), Some(true));
        assert_eq!(bitmap.view(3), Some(true));
        let (buffer, bits, offset) = bitmap.into_parts();
        assert_eq!(buffer, alloc::vec![0b0000_1101]);
        assert_eq!(bits, 4);
        assert_eq!(offset, 0);
    }

    #[test]
    fn try_from_parts_out_of_bounds() {
        let error = Bitmap::<VecBuffer>::try_from_parts(alloc::vec![0_u8], 5, 4)
            .expect_err("out of bounds");
        assert_eq!(
            error,
            BitmapError::OutOfBounds {
                offset: 4,
                bits: 5,
                bytes: 1,
            }
        );
    }

    #[test]
    #[should_panic(expected = "bitmap bits out of bounds")]
    fn from_parts_out_of_bounds() {
        let _ = Bitmap::<VecBuffer>::from_parts(alloc::vec![0_u8], 5, 4);
    }

    #[test]
    fn count_ones_ignores_padding_bits() {
        let bitmap =
            Bitmap::<VecBuffer>::try_from_parts(alloc::vec![0b1111_0000, 0b1111_1111], 10, 2)
                .expect("valid parts");
        assert_eq!(bitmap.count_ones(), 8);

        let within_one_byte = Bitmap::<VecBuffer>::try_from_parts(alloc::vec![0b1110_1101], 3, 2)
            .expect("valid parts");
        assert_eq!(within_one_byte.count_ones(), 2);
    }

    #[test]
    fn all_set_in_masks_tail_bits() {
        let bitmap = Bitmap::<VecBuffer>::all_set_in(10, Global);
        assert_eq!(
            bitmap.into_parts(),
            (alloc::vec![u8::MAX, 0b0000_0011], 10, 0)
        );

        let empty =
            Bitmap::<VecBuffer>::try_all_set_in(0, Global).expect("empty allocation succeeds");
        assert_eq!(empty.into_parts(), (alloc::vec![], 0, 0));
    }

    #[test]
    fn count_ones_matches_bit_reference() {
        // Every byte of the last pattern differs, so counting the wrong byte
        // (or a byte twice) changes the result.
        let distinct: [u8; 24] = core::array::from_fn(|index| {
            u8::try_from(index)
                .expect("index fits in u8")
                .wrapping_mul(0x9d)
                ^ 0x5a
        });
        for bytes in [[0; 24], [u8::MAX; 24], [0xa5; 24], distinct] {
            for offset in 0..24 {
                for bits in 0..=145 {
                    let buffer = &bytes[..bytes_for_bits(offset + bits)];
                    let bitmap = Bitmap::<SliceBuffer>::try_from_parts(buffer, bits, offset)
                        .expect("valid parts");
                    let expected = (offset..offset + bits)
                        .filter(|bit| bytes[bit / 8] & (1 << (bit % 8)) != 0)
                        .count();
                    assert_eq!(bitmap.count_ones(), expected);
                    assert_eq!(bitmap.any_set(), expected > 0);
                    assert_eq!(bitmap.any_unset(), expected < bits);
                }
            }
        }
    }

    #[test]
    fn any_bit_finds_single_differing_bit() {
        // Large enough to span several blocks of `ANY_BIT_BLOCK` bytes.
        const BYTES: usize = 3 * ANY_BIT_BLOCK + 5;
        for background in [0, u8::MAX] {
            for position in (0..BYTES * 8).step_by(13) {
                let mut bytes = [background; BYTES];
                bytes[position / 8] ^= 1 << (position % 8);
                for (offset, bits) in [(0, BYTES * 8), (5, BYTES * 8 - 9), (position, 1)] {
                    let bitmap =
                        Bitmap::<SliceBuffer>::try_from_parts(bytes.as_slice(), bits, offset)
                            .expect("valid parts");
                    let differs = (offset..offset + bits).contains(&position);
                    let (set, unset) = if background == 0 {
                        (differs, bits > usize::from(differs))
                    } else {
                        (bits > usize::from(differs), differs)
                    };
                    assert_eq!(bitmap.any_set(), set, "{background} {position} {offset}");
                    assert_eq!(
                        bitmap.any_unset(),
                        unset,
                        "{background} {position} {offset}"
                    );
                }
            }
        }
    }

    #[test]
    fn builder_matches_from_iter() {
        for len in 0..200 {
            let bools = (0..len).map(|index| index % 3 == 1).collect::<Vec<_>>();
            let mut builder = BitmapBuilder::<VecBuffer>::with_capacity_in(len, Global);
            for &bit in &bools {
                builder.push(bit);
            }
            let bitmap = builder.finish();
            assert_eq!(bitmap.len(), len);
            assert_eq!(bitmap.buffer.len(), bytes_for_bits(len));
            assert_eq!(bitmap.iter_views().collect::<Vec<_>>(), bools);
        }
    }

    #[test]
    fn truncate() {
        let mut bitmap = Bitmap::<VecBuffer>::from_iter([true, false, true, true]);
        bitmap.truncate(2);
        assert_eq!(bitmap.len(), 2);
        assert_eq!(bitmap.iter_views().collect::<Vec<_>>(), [true, false]);
        // Truncating beyond the length is a no-op.
        bitmap.truncate(5);
        assert_eq!(bitmap.len(), 2);
        // A subsequent extension overwrites the stale bits.
        bitmap.extend([false, false]);
        assert_eq!(
            bitmap.iter_views().collect::<Vec<_>>(),
            [true, false, false, false]
        );
    }

    #[test]
    fn into_iter_len_offset() {
        let bitmap: Bitmap<SliceBuffer> = Bitmap {
            buffer: &[0b1010_0000, 0b0000_0101],
            bits: 7,
            offset: 4,
        };
        let mut iter = bitmap.into_iter_owned();
        let mut remaining = 7;
        assert_eq!(iter.len(), remaining);
        while iter.next().is_some() {
            remaining -= 1;
            assert_eq!(iter.len(), remaining);
        }
        assert_eq!(remaining, 0);
    }
}
