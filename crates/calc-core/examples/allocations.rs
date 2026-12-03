//! Standalone, single-threaded allocation experiment.
//! The library keeps its forbid(unsafe_code) policy.
use calc_core::compile_expression;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    sync::atomic::{AtomicUsize, Ordering},
};

struct CountingAllocator;
static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: Every allocation and deallocation is forwarded unchanged to System.
// The counter uses atomics and never allocates or accesses allocation contents.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: The caller supplies the valid layout required by GlobalAlloc.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: The caller supplies the valid layout required by GlobalAlloc.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: The allocation and new size satisfy the caller's contract.
        unsafe { System.realloc(pointer, layout, size) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: The caller supplies a live allocation and its original layout.
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

fn main() {
    const RUNS: usize = 1_000;
    for source in ["2 + 3 * 4", "1 / 0", "--9223372036854775808"] {
        let program = compile_expression(source).unwrap();
        let expected = program.execute();
        let mut execution = program.prepare();

        let start = ALLOCATIONS.load(Ordering::Relaxed);
        for _ in 0..RUNS {
            assert_eq!(black_box(program.execute()), expected);
        }
        let fresh = ALLOCATIONS.load(Ordering::Relaxed) - start;

        let start = ALLOCATIONS.load(Ordering::Relaxed);
        for _ in 0..RUNS {
            assert_eq!(black_box(execution.execute()), expected);
        }
        let reused = ALLOCATIONS.load(Ordering::Relaxed) - start;
        assert_eq!(reused, 0, "prepared execution allocated");
        println!("{source:?}: runs={RUNS}, fresh={fresh}, reused={reused}");
    }
}
