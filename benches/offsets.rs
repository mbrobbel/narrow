//! Dependency-free benchmarks for variable-length (offset) collections.
//!
//! Run with `cargo bench --bench offsets`.

mod common;

use std::{alloc::Global, hint::black_box};

use common::bench;
use narrow::{
    array::Array,
    collection::{Collection, CollectionAllocIn, CollectionRealloc, owned::IntoOwned},
    length::Length,
    offset::{Offset, Offsets},
};

/// Number of variable-length items in each benchmarked collection.
const ITEMS: usize = 1 << 16;

/// Number of items in each benchmarked collection of long items.
const LONG_ITEMS: usize = 1 << 12;

/// Number of items in each benchmarked collection of fixed-length items.
const WIDE_ITEMS: usize = 1 << 10;

/// Length of each item in the collection of fixed-length items.
const WIDE_ITEM_LEN: usize = 256;

/// Number of rows in the byte-row benchmarks.
const BYTE_ROWS: usize = 1 << 8;

/// Length of each row in the byte-row benchmarks.
const BYTE_ROW_LEN: usize = 2 << 10;

/// Deterministic, irregular item length between 0 and 15.
fn item_len(index: usize) -> usize {
    index.wrapping_mul(0x9e37_79b9) >> 11 & 0xf
}

/// Deterministic, irregular item length between 64 and 191.
fn long_item_len(index: usize) -> usize {
    64 + (index.wrapping_mul(0x9e37_79b9) >> 11 & 0x7f)
}

/// Benchmarks validating `len` offsets of type `O` in
/// [`Offsets::try_from_parts`], round-tripping the parts to avoid allocations.
fn bench_try_from_parts<O: Offset>(name: &str, len: usize) {
    let offsets = (0..len)
        .scan(0, |end, index| {
            let start = *end;
            *end += item_len(index);
            Some(O::try_from(start).expect("offset fits"))
        })
        .collect::<Vec<O>>();
    let data = vec![0_u8; offsets.last().map_or(0, |&last| last.as_usize())];
    let mut parts = Some((data, offsets));
    bench(name, || {
        let (data, offsets) = parts.take().expect("parts");
        let offsets = Offsets::<Vec<u8>, O>::try_from_parts(black_box(data), black_box(offsets))
            .expect("valid offsets");
        parts = Some(offsets.into_parts());
    });
}

fn main() {
    let lists = (0..ITEMS)
        .map(|index| {
            (0..item_len(index))
                .map(|value| u32::try_from(value).expect("small"))
                .collect()
        })
        .collect::<Vec<Vec<u32>>>();
    let offsets = lists.iter().cloned().collect::<Offsets<Vec<u32>>>();
    let long = (0..LONG_ITEMS)
        .map(|index| {
            (0..long_item_len(index))
                .map(|value| u32::try_from(value).expect("small"))
                .collect::<Vec<_>>()
        })
        .collect::<Offsets<Vec<u32>>>();
    let wide_lists = (0..WIDE_ITEMS)
        .map(|index| {
            (0..WIDE_ITEM_LEN)
                .map(|value| u32::try_from(index ^ value).expect("small"))
                .collect()
        })
        .collect::<Vec<Vec<u32>>>();
    let wide = wide_lists.iter().cloned().collect::<Offsets<Vec<u32>>>();
    let wide_array = wide_lists.iter().cloned().collect::<Array<Vec<u32>>>();
    let wide_nullable = wide_lists
        .iter()
        .enumerate()
        .map(|(index, list)| {
            list.iter()
                .enumerate()
                .map(|(column, &value)| ((index + column) % 3 != 0).then_some(value))
                .collect::<Vec<_>>()
        })
        .collect::<Array<Vec<Option<u32>>>>();
    let nullable = lists
        .iter()
        .enumerate()
        .map(|(index, list)| {
            list.iter()
                .map(|&value| (index % 3 != 0).then_some(value))
                .collect()
        })
        .collect::<Offsets<Vec<Option<u32>>>>();
    let nested = (0..LONG_ITEMS)
        .map(|index| {
            (0..item_len(index))
                .map(|len| (0..u32::try_from(len).expect("small")).collect())
                .collect()
        })
        .collect::<Offsets<Offsets<Vec<u32>>>>();

    bench("offsets view(index) len sum", || {
        let offsets = black_box(&offsets);
        (0..ITEMS)
            .map(|index| offsets.view(index).map_or(0, |item| item.len()))
            .sum::<usize>()
    });
    bench("offsets iter_views len sum", || {
        black_box(&offsets)
            .iter_views()
            .map(|item| item.len())
            .sum::<usize>()
    });
    bench("offsets iter_views borrowed values sum", || {
        black_box(&offsets)
            .iter_views()
            .map(|item| item.iter_views().sum::<u32>())
            .sum::<u32>()
    });
    bench("offsets iter_views owned values sum", || {
        black_box(&offsets)
            .iter_views()
            .flat_map(|item| item.into_iter_owned())
            .sum::<u32>()
    });
    bench("offsets iter_views into_owned", || {
        black_box(&offsets)
            .iter_views()
            .map(IntoOwned::<Vec<u32>>::into_owned)
            .map(|item| black_box(item).len())
            .sum::<usize>()
    });
    bench("offsets try_from_iter_in 2 KiB byte rows", || {
        let rows = (0..BYTE_ROWS).map(|_| vec![0xab_u8; BYTE_ROW_LEN]);
        <Offsets<Vec<u8>> as CollectionAllocIn>::try_from_iter_in(black_box(rows), Global)
            .expect("allocation succeeds")
    });
    bench("vec try_extend u32", || {
        let mut values = Vec::<u32>::new();
        let items = 0..u32::try_from(ITEMS).expect("fits");
        CollectionRealloc::try_extend(&mut values, black_box(items)).expect("allocation succeeds");
        values
    });
    bench("vec try_from_iter_in u32", || {
        let items = 0..u32::try_from(ITEMS).expect("fits");
        <Vec<u32> as CollectionAllocIn>::try_from_iter_in(black_box(items), Global)
            .expect("allocation succeeds")
    });
    bench("offsets clone (baseline)", || black_box(&offsets).clone());
    bench("offsets clone + into_iter_owned len sum", || {
        black_box(&offsets)
            .clone()
            .into_iter_owned()
            .map(|item| item.len())
            .sum::<usize>()
    });
    bench("offsets clone + into_iter_owned collect", || {
        black_box(&offsets)
            .clone()
            .into_iter_owned()
            .collect::<Vec<Vec<u32>>>()
    });
    bench("long offsets iter_views values sum", || {
        black_box(&long)
            .iter_views()
            .map(|item| item.iter_views().sum::<u32>())
            .sum::<u32>()
    });
    bench("long offsets iter_views values max", || {
        black_box(&long)
            .iter_views()
            .filter_map(|item| item.iter_views().max())
            .sum::<u32>()
    });
    bench("long offsets iter_views into_owned", || {
        black_box(&long)
            .iter_views()
            .map(IntoOwned::<Vec<u32>>::into_owned)
            .map(|item| black_box(item).len())
            .sum::<usize>()
    });
    bench("long into_iter_owned extend", || {
        let mut row = Vec::<u32>::new();
        for item in black_box(&long).iter_views() {
            row.clear();
            row.extend(item.into_iter_owned());
            black_box(&row);
        }
    });
    bench("256-value slices to_vec (baseline)", || {
        black_box(&wide_lists)
            .iter()
            .map(|item| black_box(item.to_vec()).len())
            .sum::<usize>()
    });
    bench("256-value offsets iter_views into_owned", || {
        black_box(&wide)
            .iter_views()
            .map(IntoOwned::<Vec<u32>>::into_owned)
            .map(|item| black_box(item).len())
            .sum::<usize>()
    });
    bench("256-value into_iter_owned collect", || {
        black_box(&wide)
            .iter_views()
            .map(|item| black_box(item.into_iter_owned().collect::<Vec<u32>>()).len())
            .sum::<usize>()
    });
    bench("256-value array into_iter_owned collect", || {
        black_box(&wide_array)
            .iter_views()
            .map(|item| black_box(item.into_iter_owned().collect::<Vec<u32>>()).len())
            .sum::<usize>()
    });
    bench("256-value array iter_views into_owned", || {
        black_box(&wide_array)
            .iter_views()
            .map(IntoOwned::<Vec<u32>>::into_owned)
            .map(|item| black_box(item).len())
            .sum::<usize>()
    });
    bench("256-value into_iter_owned extend", || {
        let mut row = Vec::<u32>::with_capacity(WIDE_ITEM_LEN);
        for item in black_box(&wide).iter_views() {
            row.clear();
            row.extend(item.into_iter_owned());
            black_box(&row);
        }
    });
    bench("256-value array into_iter_owned extend", || {
        let mut row = Vec::<u32>::with_capacity(WIDE_ITEM_LEN);
        for item in black_box(&wide_array).iter_views() {
            row.clear();
            row.extend(item.into_iter_owned());
            black_box(&row);
        }
    });
    bench("short into_iter_owned collect", || {
        black_box(&offsets)
            .iter_views()
            .map(|item| black_box(item.into_iter_owned().collect::<Vec<u32>>()).len())
            .sum::<usize>()
    });
    bench("256-value nullable rows iter_views nth(last) sum", || {
        black_box(&wide_nullable)
            .iter_views()
            .filter_map(|row| row.iter_views().nth(black_box(WIDE_ITEM_LEN - 1)).flatten())
            .sum::<u32>()
    });
    bench("nullable offsets iter_views values sum", || {
        black_box(&nullable)
            .iter_views()
            .map(|item| item.iter_views().flatten().fold(0_u32, u32::wrapping_add))
            .fold(0_u32, u32::wrapping_add)
    });
    bench("nullable offsets iter_views into_owned", || {
        black_box(&nullable)
            .iter_views()
            .map(IntoOwned::<Vec<Option<u32>>>::into_owned)
            .map(|item| black_box(item).len())
            .sum::<usize>()
    });
    bench("nullable clone + into_iter_owned collect", || {
        black_box(&nullable)
            .clone()
            .into_iter_owned()
            .collect::<Vec<Vec<Option<u32>>>>()
    });
    bench("nested offsets iter_views into_owned", || {
        black_box(&nested)
            .iter_views()
            .map(IntoOwned::<Vec<Vec<u32>>>::into_owned)
            .map(|item| black_box(item).len())
            .sum::<usize>()
    });
    bench("nested clone + into_iter_owned collect", || {
        black_box(&nested)
            .clone()
            .into_iter_owned()
            .collect::<Vec<Vec<Vec<u32>>>>()
    });
    bench("long clone + into_iter_owned collect", || {
        black_box(&long)
            .clone()
            .into_iter_owned()
            .collect::<Vec<Vec<u32>>>()
    });

    for (len, label) in [(1 << 10, "1Ki"), (1 << 16, "64Ki"), (1 << 22, "4Mi")] {
        bench_try_from_parts::<i32>(&format!("offsets try_from_parts i32 {label}"), len);
        bench_try_from_parts::<i64>(&format!("offsets try_from_parts i64 {label}"), len);
    }
}
