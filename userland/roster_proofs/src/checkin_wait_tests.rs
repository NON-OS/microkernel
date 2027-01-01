// NONOS Operating System (AGPL-3.0-or-later)
//! The wait of the boot CPU for the others: it ends by the clock, and ends
//! all the same when the clock has stopped.

use crate::arch::aarch64::boot::multicore::checkin_wait::{CheckinWait, CHECKIN_NS, STILL_LOOKS};

const FIRST: u64 = 769 * 1_000_000_000;

#[test]
fn the_wait_ends_when_the_time_is_up_and_not_before() {
    let mut wait = CheckinWait::new(FIRST);
    assert!(!wait.is_over(FIRST + 1));
    assert!(!wait.is_over(FIRST + CHECKIN_NS - 1));
    assert!(wait.is_over(FIRST + CHECKIN_NS));
}

#[test]
fn a_clock_that_has_stopped_ends_the_wait_too() {
    for stopped_at in [0, FIRST, u64::MAX] {
        let mut wait = CheckinWait::new(stopped_at);
        let looks = (1..=STILL_LOOKS).find(|_| wait.is_over(stopped_at));
        assert_eq!(looks, Some(STILL_LOOKS));
        assert!(wait.is_over(stopped_at), "the next core is not waited for again");
    }
}

#[test]
fn a_slow_clock_has_not_stopped() {
    let mut wait = CheckinWait::new(FIRST);
    for now in FIRST..FIRST + 3 {
        assert!((1..STILL_LOOKS).all(|_| !wait.is_over(now)));
    }
}
