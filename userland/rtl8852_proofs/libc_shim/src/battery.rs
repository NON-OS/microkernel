// NONOS Operating System (AGPL-3.0-or-later)

//! The battery as the mounted driver reads it: the rule is the capsule's own
//! (`libc/src/battery_low.rs`), and the word it reads is the proof's to set.

use std::cell::Cell;

#[path = "../../../libc/src/battery_low.rs"]
mod rule;
pub use rule::{battery_low, LOW_BATTERY_REST_MS, LOW_PERCENT};

thread_local! {
    // No fresh report: an errno, so not low.
    static WORD: Cell<i64> = const { Cell::new(-19) };
}

/// The battery word the next readings return, as `mk_battery_state` lays it out.
pub fn set_battery_state(word: i64) {
    WORD.with(|w| w.set(word));
}

pub fn mk_battery_state() -> i64 {
    WORD.with(Cell::get)
}

pub fn on_low_battery() -> bool {
    battery_low(mk_battery_state())
}
