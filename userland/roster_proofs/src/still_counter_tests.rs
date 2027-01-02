// NONOS Operating System (AGPL-3.0-or-later)
//! Every wait by the counter ends when the counter stands still, and ends by
//! the time when it moves, however slowly.

use crate::arch::aarch64::boot::multicore::checkin_wait::STILL_LOOKS;
use crate::bring_up_tests::quiet;
use crate::clock::{LOOKS, STEP};
use crate::sys::serial::SAID;
use crate::{delay, gic_wait};

const LINE: &str = "[TIMER] the counter stands still: a wait of us=150000 is cut short";

fn looks(step: u64, run: impl FnOnce()) -> u64 {
    STEP.set(step);
    LOOKS.set(0);
    run();
    LOOKS.get()
}

#[test]
fn a_delay_ends_by_the_time_or_says_the_counter_stands_still() {
    let _turn = quiet();
    // The first look starts the wait, so it is one look more than the steps.
    assert_eq!(looks(1_000_000, || delay::delay_ms(150)), 151);
    assert_eq!(looks(1_000, || delay::delay_us(20)), 21);
    // Past the time a core has to check in, which is no limit here.
    assert_eq!(looks(1_000_000, || delay::delay_ms(4_000)), 4_001);
    assert!(SAID.lock().unwrap().is_empty());
    let still = looks(0, || delay::delay_ms(150));
    assert_eq!(still, u64::from(STILL_LOOKS) + 1);
    assert_eq!(*SAID.lock().unwrap(), [LINE]);
}

#[test]
fn a_gic_that_does_not_answer_is_given_up_when_the_counter_stands_still() {
    let mut given_up = true;
    let still = looks(0, || given_up = !gic_wait::until(|| false));
    assert!(given_up && still >= u64::from(STILL_LOOKS));
    let moving = looks(1_000_000, || given_up = !gic_wait::until(|| false));
    assert!(given_up && (11..14).contains(&moving), "{moving}");
    assert!(gic_wait::until(|| true));
}

#[test]
fn a_restart_waits_through_the_delay_that_ends() {
    let window = include_str!("../../../src/arch/aarch64/apple/wdt_window.rs");
    assert!(window.contains("timer::delay_ms(u64::from(RESET_WAIT_MS));"));
    assert!(!window.contains("monotonic_ns"));
}
