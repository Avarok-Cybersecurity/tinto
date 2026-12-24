//! A global allocator that counts allocations on the current thread, only while counting is
//! switched on, so timed runs pay one relaxed load per allocation and nothing else.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};

static COUNTING: AtomicBool = AtomicBool::new(false);

thread_local! {
    static COUNT: Cell<u64> = const { Cell::new(0) };
}

pub struct Counting;

impl Counting {
    fn note(&self) {
        if COUNTING.load(Ordering::Relaxed) {
            COUNT.with(|c| c.set(c.get() + 1));
        }
    }
}

// SAFETY: every call is forwarded unchanged to the system allocator.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        self.note();
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        self.note();
        System.realloc(ptr, layout, new_size)
    }
}

/// Allocations per call of `op`, averaged over `calls` calls on this thread.
pub fn allocations_per_op(op: &impl Fn(&mut String), calls: u64) -> f64 {
    let mut sink = String::with_capacity(16 * 1024);
    op(&mut sink);
    let before = COUNT.with(Cell::get);
    COUNTING.store(true, Ordering::SeqCst);
    for _ in 0..calls {
        sink.clear();
        op(&mut sink);
    }
    COUNTING.store(false, Ordering::SeqCst);
    (COUNT.with(Cell::get) - before) as f64 / calls as f64
}
