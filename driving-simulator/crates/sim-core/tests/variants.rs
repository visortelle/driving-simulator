//! A vehicle file is read and checked at a cost in proportion to its variants: the menu reads every file while the game
//! waits. The cost is counted as the memory asked for, by an allocator of this file's own: a time would depend on the
//! machine.

use sim_core::VehicleParams;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

const SEDAN: &str = include_str!("../../../data/vehicles/sedan.toml");

thread_local! {
    /// The bytes this thread has asked for.
    static ASKED: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

// SAFETY: the system's allocator does all of it; this one only counts.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ASKED.set(ASKED.get() + layout.size());
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, memory: *mut u8, layout: Layout) {
        unsafe { System.dealloc(memory, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// The sedan's file with `count` variants.
fn with_variants(count: usize) -> String {
    let mut text = SEDAN.to_string();
    for index in 1..=count {
        text += &format!(
            r#"
[[variant]]
key = "v{index}"
name = "Variant {index}"
[variant.steering]
max_angle_deg = 35.0
turns_lock_to_lock = 2.8
half_angle_speed_kmh = 45.0
rate_deg_per_s = 80.0
[variant.drivetrain]
scheme = "automatic_v0"
max_force_n = 4500.0
max_power_kw = 85.0
reverse_max_speed_kmh = 15.0
[variant.drivetrain.starter]
lock = "park_or_neutral"
time_s = 1.0
"#
        );
    }
    text
}

#[test]
fn finding_f1_many_variants_are_read_and_checked_in_proportion() {
    let bytes = [500, 1000, 2000].map(|count| {
        let text = with_variants(count);
        let before = ASKED.get();
        VehicleParams::from_toml(&text).unwrap().check().unwrap();
        ASKED.get() - before
    });
    // Twice the variants, twice the memory; a copy of them all for each would take four times.
    assert!(
        bytes[1] < 3 * bytes[0] && bytes[2] < 3 * bytes[1],
        "500, 1000 and 2000 variants took {bytes:?} bytes"
    );
}
