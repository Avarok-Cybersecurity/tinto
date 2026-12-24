//! Formatting a built value allocates nothing: no width, width without an embedded reset,
//! precision, embedded resets without a width, and a value whose colour is off.
#![cfg(not(feature = "no-color"))]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::fmt::Write;

use tinto::*;

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

/// Counts allocations and reallocations made on the current thread.
struct Counting;

// SAFETY: every call is forwarded unchanged to the system allocator.
#[allow(unsafe_code)]
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.with(|n| n.set(n.get() + 1));
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.with(|n| n.set(n.get() + 1));
        System.realloc(ptr, layout, new_size)
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// Allocations made by `f`, which writes into a sink that has room already.
fn allocations(f: impl FnOnce(&mut String) -> std::fmt::Result) -> usize {
    let mut sink = String::with_capacity(16 * 1024);
    let before = ALLOCATIONS.with(Cell::get);
    f(&mut sink).expect("formatting into a String cannot fail");
    let after = ALLOCATIONS.with(Cell::get);
    assert!(!sink.is_empty());
    after - before
}

#[test]
fn formatting_does_not_allocate() {
    control::set_override(true);
    let built = "hello".red().bold().on_blue();
    let reset = "a\x1b[0mb\x1b[0m".green().italic();
    let palette = "hello".ansi_color(100).on_ansi_color(7);
    let fallback = "hello".truecolor(1, 2, 3);
    let long = "x".repeat(4096).cyan();
    std::env::remove_var("COLORTERM");

    assert_eq!(allocations(|s| write!(s, "{built}")), 0, "no width");
    assert_eq!(
        allocations(|s| write!(s, "{built:>20}")),
        0,
        "width, no embedded reset"
    );
    assert_eq!(
        allocations(|s| write!(s, "{built:*^9.3}")),
        0,
        "fill, width and precision"
    );
    assert_eq!(
        allocations(|s| write!(s, "{reset}")),
        0,
        "embedded resets, no width"
    );
    assert_eq!(
        allocations(|s| write!(s, "{palette}")),
        0,
        "256-colour palette"
    );
    assert_eq!(allocations(|s| write!(s, "{long}")), 0, "4 KiB input");

    // Reading COLORTERM goes through std::env, whose allocations are the platform's: on
    // Windows std converts the variable name to UTF-16 in a heap buffer even when the variable
    // is unset, so the counts below hold only elsewhere. The format path itself is covered
    // above on every platform.
    #[cfg(not(windows))]
    {
        assert_eq!(
            allocations(|s| write!(s, "{fallback}")),
            0,
            "TrueColor, COLORTERM unset"
        );
        // A set COLORTERM costs the one allocation std::env::var makes for its value.
        std::env::set_var("COLORTERM", "truecolor");
        assert_eq!(
            allocations(|s| write!(s, "{fallback}")),
            1,
            "TrueColor, COLORTERM set"
        );
    }

    control::set_override(false);
    assert_eq!(allocations(|s| write!(s, "{built:>20}")), 0, "colour off");
    assert_eq!(
        allocations(|s| write!(s, "{fallback}")),
        0,
        "colour off, TrueColor"
    );
}
