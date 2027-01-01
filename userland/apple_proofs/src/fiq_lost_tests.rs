// NONOS Operating System (AGPL-3.0-or-later)
//! A FIQ nothing explains is let go, and a source that stays up is not.

use crate::apple::fiq_lost::{after, LOST_MAX};

const ENTRY: &str = include_str!("../../../src/arch/aarch64/interrupt_controller/apple_aic/fiq.rs");

/// The FIQ of a run that says a source is stuck, `explained` saying which
/// FIQs a source was found for.
fn stops_at(fiqs: u32, explained: impl Fn(u32) -> bool) -> Option<u32> {
    let mut run = 0;
    (1..=fiqs).find(|n| {
        let (next, stuck) = after(run, explained(*n));
        run = next;
        stuck
    })
}

#[test]
fn one_withdrawn_now_and_then_never_stops_the_core() {
    assert_eq!(stops_at(100_000, |n| n % 2 == 0), None);
    assert_eq!(stops_at(100_000, |n| n % (LOST_MAX + 1) == 0), None);
}

#[test]
fn a_source_that_stays_up_is_said_within_a_bounded_run() {
    assert_eq!(stops_at(100_000, |_| false), Some(LOST_MAX + 1));
    assert_eq!(stops_at(100_000, |n| n <= 10), Some(10 + LOST_MAX + 1));
    assert_eq!(after(u32::MAX, false), (u32::MAX, true));
}

#[test]
fn the_entry_counts_every_fiq_it_takes() {
    let at = |mark: &str| ENTRY.find(mark).unwrap_or_else(|| panic!("no `{mark}`"));
    assert!(at("one_source();") < at("fiq_lost::after("));
    assert!(at("fiq_lost::after(") < at("slot.store(run"));
    assert!(ENTRY.contains("if explained || stuck {"));
}
