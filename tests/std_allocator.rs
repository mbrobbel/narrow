//! Arrays whose buffers allocate with a [`std::alloc::Allocator`].

use std::{
    alloc::{AllocError, Allocator, Global, Layout},
    cell::Cell,
    ptr::NonNull,
};

use narrow::{
    array::Array,
    buffer::{BoxBuffer, VecBuffer},
    collection::{Collection, CollectionAllocIn, CollectionRealloc, TryReserveError},
    layout::null::Nulls,
    length::Length,
};

/// Forwards to [`Global`] and counts the allocations that are still live.
#[derive(Clone)]
struct Counting<'count>(&'count Cell<isize>);

// SAFETY: Every operation forwards to `Global` with the same arguments.
unsafe impl Allocator for Counting<'_> {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let memory = Global.allocate(layout)?;
        self.0.set(self.0.get().strict_add(1));
        Ok(memory)
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        self.0.set(self.0.get().strict_sub(1));
        // SAFETY: `ptr` was allocated by `Global` with `layout`, as the caller
        // guarantees it was allocated by this allocator.
        unsafe { Global.deallocate(ptr, layout) };
    }
}

/// Limits new allocations but always allows [`Global`] to shrink a block.
#[derive(Clone, Copy)]
struct Limited<'budget>(&'budget Cell<usize>);

// SAFETY: Every operation that succeeds forwards to `Global` with the same
// arguments.
unsafe impl Allocator for Limited<'_> {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let remaining = self.0.get().checked_sub(1).ok_or(AllocError)?;
        self.0.set(remaining);
        Global.allocate(layout)
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        // SAFETY: `ptr` was allocated by `Global` with `layout`, as the caller
        // guarantees it was allocated by this allocator.
        unsafe { Global.deallocate(ptr, layout) };
    }

    unsafe fn shrink(
        &self,
        ptr: NonNull<u8>,
        old_layout: Layout,
        new_layout: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        // SAFETY: The block came from Global and the caller guarantees both layouts.
        unsafe { Global.shrink(ptr, old_layout, new_layout) }
    }
}

/// Forwards to [`Global`] but fails to shrink, which aborts code that shrinks
/// infallibly.
#[derive(Clone, Copy, Debug)]
struct NoShrink;

// SAFETY: Every operation that succeeds forwards to `Global` with the same
// arguments.
unsafe impl Allocator for NoShrink {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        Global.allocate(layout)
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        // SAFETY: `ptr` was allocated by `Global` with `layout`, as the caller
        // guarantees it was allocated by this allocator.
        unsafe { Global.deallocate(ptr, layout) };
    }

    unsafe fn shrink(
        &self,
        _: NonNull<u8>,
        _: Layout,
        _: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        Err(AllocError)
    }
}

/// An allocator that never provides memory.
#[derive(Clone, Copy, Debug)]
struct Failing;

// SAFETY: It never returns memory, so there is nothing to deallocate.
unsafe impl Allocator for Failing {
    fn allocate(&self, _: Layout) -> Result<NonNull<[u8]>, AllocError> {
        Err(AllocError)
    }

    unsafe fn deallocate(&self, _: NonNull<u8>, _: Layout) {
        unreachable!("no memory was allocated");
    }
}

#[test]
fn from_iter_in_uses_the_supplied_allocator_for_an_owned_vec() {
    let source = Cell::new(0);
    let destination = Cell::new(0);
    let mut input = Vec::new_in(Counting(&source));
    input.push(42_i32);
    assert_eq!(source.get(), 1);

    let values = Array::<i32, VecBuffer<_>>::from_iter_in(input, Counting(&destination));
    assert_eq!(source.get(), 0);
    assert_eq!(destination.get(), 1);
    assert_eq!(values.owned(0), Some(42));
    drop(values);
    assert_eq!(destination.get(), 0);

    let mut input = Vec::new_in(Counting(&source));
    input.push(42_i32);
    let boxed = Array::<i32, BoxBuffer<_>>::from_iter_in(input, Counting(&destination));
    assert_eq!(source.get(), 0);
    assert_eq!(destination.get(), 1);
    assert_eq!(boxed.owned(0), Some(42));
    drop(boxed);
    assert_eq!(destination.get(), 0);
}

#[test]
fn nested_arrays_allocate_every_buffer_with_the_allocator() {
    type Lists<'count> = Array<Option<Vec<i32>>, VecBuffer<Counting<'count>>>;

    let live = Cell::new(0);
    {
        let mut lists = Lists::from_iter_in([Some(vec![1, 2]), None], Counting(&live));
        // Validity, offsets and values.
        assert_eq!(live.get(), 3);

        lists
            .try_extend([Some(vec![3])])
            .expect("allocation succeeds");
        assert_eq!(
            lists.into_iter_owned().collect::<Vec<_>>(),
            [Some(vec![1, 2]), None, Some(vec![3])]
        );
    }
    assert_eq!(live.get(), 0);
}

#[test]
fn boxed_arrays_allocate_with_the_allocator() {
    let live = Cell::new(0);
    {
        let array = Array::<i32, BoxBuffer<Counting<'_>>>::from_iter_in([1, 2, 3], Counting(&live));
        assert_eq!(live.get(), 1);
        assert_eq!(array.iter_views().collect::<Vec<_>>(), [1, 2, 3]);
    }
    assert_eq!(live.get(), 0);
}

#[test]
fn allocator_failures_are_reported() {
    let budget = Cell::new(0);
    let result = Array::<Vec<()>, VecBuffer<_>>::try_from_iter_in([vec![()]], Limited(&budget));
    assert_eq!(
        result.expect_err("the offsets require an allocation"),
        TryReserveError::AllocError(AllocError)
    );

    assert_eq!(
        Array::<i32, VecBuffer<Failing>>::try_from_iter_in([1], Failing).map(|_| ()),
        Err(TryReserveError::AllocError(AllocError))
    );
    let empty = Array::<i32, VecBuffer<Failing>>::try_from_iter_in([], Failing)
        .expect("an empty array allocates nothing");
    assert_eq!(empty.len(), 0);
}

#[test]
fn failed_extends_keep_the_array_unchanged() {
    type Lists<'budget> = Array<Option<Vec<i32>>, VecBuffer<Limited<'budget>>>;

    // Enough for the validity, offsets and values of the initial array, and
    // for growing one of them before another fails to grow.
    let budget = Cell::new(4);
    let mut lists = Lists::try_from_iter_in([Some(vec![1, 2]), None], Limited(&budget))
        .expect("allocation succeeds");
    assert_eq!(budget.get(), 1);

    assert_eq!(
        lists.try_extend([Some(vec![3; 64]), None]),
        Err(TryReserveError::AllocError(AllocError))
    );
    assert_eq!(
        lists.into_iter_owned().collect::<Vec<_>>(),
        [Some(vec![1, 2]), None]
    );
}

#[test]
fn failed_offset_growth_rolls_back_appended_child_values() {
    let budget = Cell::new(4);
    let mut lists = Array::<Option<Vec<i32>>, VecBuffer<_>>::try_from_iter_in(
        [Some(vec![1, 2]), None],
        Limited(&budget),
    )
    .expect("allocation succeeds");

    // Hide the row count so the last allocation grows the child before
    // the offsets run out of space.
    let mut rows = [Some(vec![3; 64]), None].into_iter().filter(|_| true);
    assert_eq!(
        lists.try_extend(&mut rows),
        Err(TryReserveError::AllocError(AllocError))
    );
    assert_eq!(budget.get(), 0);
    assert_eq!(rows.next(), Some(None));
    assert_eq!(
        lists.iter_owned_range(0..lists.len()).collect::<Vec<_>>(),
        [Some(vec![1, 2]), None]
    );
    let (data, validity) = lists.into_buffer().into_buffer().into_parts();
    let (child, offsets) = data.into_parts();
    assert_eq!(child.into_buffer().as_slice(), [1, 2]);
    assert_eq!(offsets.as_slice(), [0, 2, 2]);
    assert_eq!(validity.expect("nullable rows").len(), 2);
}

#[test]
fn boxed_arrays_report_allocator_failures() {
    assert_eq!(
        Array::<i32, BoxBuffer<Failing>>::try_from_iter_in([1], Failing).map(|_| ()),
        Err(TryReserveError::AllocError(AllocError))
    );

    // An iterator whose size hint is too low leaves spare capacity to drop.
    let live = Cell::new(0);
    {
        let items = [1, 2, 3].into_iter().filter(|_| true);
        let array = Array::<i32, BoxBuffer<Counting<'_>>>::try_from_iter_in(items, Counting(&live))
            .expect("allocation succeeds");
        assert_eq!(live.get(), 1);
        assert_eq!(array.iter_views().collect::<Vec<_>>(), [1, 2, 3]);
    }
    assert_eq!(live.get(), 0);
}

#[test]
fn boxed_arrays_support_allocators_that_cannot_shrink() {
    // An iterator whose size hint is too low leaves spare capacity, which a
    // boxed slice must not shrink in place with an allocator that can fail.
    let items = [1, 2, 3].into_iter().filter(|_| true);
    let array = Array::<i32, BoxBuffer<NoShrink>>::try_from_iter_in(items, NoShrink)
        .expect("allocation succeeds");
    assert_eq!(array.iter_views().collect::<Vec<_>>(), [1, 2, 3]);

    let items = [1, 2, 3].into_iter().filter(|_| true);
    let array = Array::<i32, BoxBuffer<NoShrink>>::from_iter_in(items, NoShrink);
    assert_eq!(array.iter_views().collect::<Vec<_>>(), [1, 2, 3]);
}

#[test]
fn borrowed_allocator_survives_growth_and_owned_iteration() {
    let live = Cell::new(0);
    let alloc = Counting(&live);
    let mut values = Array::<i32, VecBuffer<&Counting<'_>>>::try_from_iter_in([1, 2], &alloc)
        .expect("allocation succeeds");
    assert!(std::ptr::eq(values.allocator(), &alloc));
    values.try_extend(3..=128).expect("growth succeeds");
    assert_eq!(live.get(), 1);
    let mut items = values.into_iter_owned();
    assert_eq!(items.next(), Some(1));
    assert_eq!(live.get(), 1);
    drop(items);
    assert_eq!(live.get(), 0);
}

#[test]
fn late_growth_failure_restores_values_and_reports_the_error() {
    let budget = Cell::new(1);
    let alloc = Limited(&budget);
    let mut values = Vec::with_capacity_in(2, &alloc);
    values.push(42_u32);
    let mut items = (0..3).filter(|_| true);
    assert_eq!(
        CollectionRealloc::try_extend(&mut values, &mut items),
        Err(TryReserveError::AllocError(AllocError))
    );
    assert_eq!(values, [42]);
    assert_eq!(items.next(), Some(2));
    assert_eq!(
        CollectionRealloc::try_reserve(&mut values, usize::MAX),
        Err(TryReserveError::CapacityOverflow)
    );
}

#[test]
fn nulls_with_a_known_length_retain_the_handle_without_allocating() {
    let budget = Cell::new(0);
    let alloc = Limited(&budget);
    let values = Array::<(), VecBuffer<_>>::from_buffer(Nulls::new_in(usize::MAX, &alloc));
    assert_eq!(values.len(), usize::MAX);
    assert!(std::ptr::eq(values.allocator(), &alloc));
}

#[test]
fn nested_nulls_keep_the_allocator_without_allocating_values() {
    let live = Cell::new(0);
    let alloc = Counting(&live);
    let mut values =
        Array::<Vec<()>, VecBuffer<&Counting<'_>>>::try_from_iter_in([vec![(); 3], vec![]], &alloc)
            .expect("allocation succeeds");
    assert_eq!(live.get(), 1);
    assert!(std::ptr::eq(values.allocator(), &alloc));
    values.try_extend([vec![(); 2]]).expect("growth succeeds");
    assert_eq!(
        values.iter_owned_range(0..values.len()).collect::<Vec<_>>(),
        [vec![(); 3], vec![], vec![(); 2]]
    );
    drop(values);
    assert_eq!(live.get(), 0);
}

#[test]
fn boxed_slice_reports_failure_to_remove_spare_capacity() {
    // A loose lower bound leaves spare capacity. The replacement allocation fails.
    let budget = Cell::new(1);
    let alloc = Limited(&budget);
    let items = [1, 2, 3].into_iter().filter(|_| true);
    assert_eq!(
        <Box<[u32], _> as CollectionAllocIn>::try_from_iter_in(items, &alloc),
        Err(TryReserveError::AllocError(AllocError))
    );
    assert_eq!(budget.get(), 0);

    // The infallible constructor can still shrink the original allocation.
    budget.set(1);
    let items = [1, 2, 3].into_iter().filter(|_| true);
    let boxed = <Box<[u32], _> as CollectionAllocIn>::from_iter_in(items, &alloc);
    assert_eq!(&*boxed, [1, 2, 3]);
    assert_eq!(budget.get(), 0);
}

#[test]
fn boxed_slice_handles_zero_size_and_empty_inputs() {
    let empty = <Box<[u32], _> as CollectionAllocIn>::try_with_capacity_in(4, NoShrink)
        .expect("an empty slice does not shrink in place");
    assert!(empty.is_empty());
    let units = <Box<[()], _> as CollectionAllocIn>::try_from_iter_in([(); 3], Failing)
        .expect("no allocation needed");
    assert_eq!(units.len(), 3);
}

#[test]
fn nullable_lists_of_nulls_allocate_only_offsets_and_validity() {
    let live = Cell::new(0);
    let alloc = Counting(&live);
    let rows = [Some(vec![(); 2]), None, Some(vec![])];
    let array = Array::<Option<Vec<()>>, VecBuffer<_>>::from_iter_in(rows.clone(), &alloc);
    assert_eq!(live.get(), 2);
    assert!(std::ptr::eq(array.allocator(), &alloc));
    assert_eq!(array.into_iter_owned().collect::<Vec<_>>(), rows);
    assert_eq!(live.get(), 0);
}
