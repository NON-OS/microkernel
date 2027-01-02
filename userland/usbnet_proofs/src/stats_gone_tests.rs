// NONOS Operating System (AGPL-3.0-or-later)
//! What tells a device gone: its failed transfers, and the looks it did
//! not answer, each ended by what ends it.

use crate::nnet::{Stats, DOWN_FOR_MS};
use crate::run::LOST_AFTER;

const LOST: Result<(), i32> = Err(-71);

#[test]
fn failed_looks_far_apart_never_add_up() {
    let mut s = Stats::default();
    for _ in 0..10 * LOST_AFTER {
        s.ticked(LOST);
        assert_eq!(s.unanswered(), 1);
        s.ticked(Ok(()));
        assert_eq!(s.unanswered(), 0, "it answered");
    }
    assert_eq!(s.failing, 10 * LOST_AFTER, "no frame moved all the while");
}

#[test]
fn an_answered_look_hides_no_failed_send() {
    let mut s = Stats::default();
    for n in 1..=LOST_AFTER {
        s.tx(Err(-5));
        s.ticked(LOST);
        s.ticked(Ok(()));
        assert_eq!(s.unanswered(), n);
    }
}

#[test]
fn looks_failed_in_a_row_tell_it_with_the_sends_or_alone() {
    let mut s = Stats::default();
    (0..LOST_AFTER).for_each(|_| s.ticked(LOST));
    assert_eq!(s.unanswered(), LOST_AFTER);
    s.rx(Ok(Some(60)));
    assert_eq!((s.unanswered(), s.failing), (0, 0), "a frame clears both");
    (0..3).for_each(|_| s.ticked(LOST));
    (0..2).for_each(|_| s.rx(Err(-5)));
    assert_eq!(s.unanswered(), 5);
    s.lost();
    assert_eq!((s.unanswered(), s.failing, s.losses), (0, 0, 1), "the next one starts clean");
}

/// The link an up device is answered with at `now`.
fn link(s: &mut Stats, now: u64) -> bool {
    s.held.tell(now);
    s.held.link(true)
}

#[test]
fn after_a_loss_the_link_reads_down_to_any_number_of_askers() {
    let mut s = Stats::default();
    s.bound(10);
    assert!(link(&mut s, 10), "no loss, nothing held");
    s.lost();
    assert!((0..50).all(|n| !link(&mut s, 20 + n)), "until one is bound");
    s.bound(5_000);
    assert!((0..50).all(|_| !link(&mut s, 5_000)), "calls given up on use nothing up");
    assert!(!link(&mut s, 4_999 + DOWN_FOR_MS));
    assert!(link(&mut s, 5_000 + DOWN_FOR_MS));
    assert!(!s.held.link(false), "a device that says down is down");
    assert_eq!((s.binds, s.losses), (2, 1));
}

#[test]
fn one_lost_while_held_starts_the_wait_over_and_no_clock_holds_it_for_ever() {
    let mut s = Stats::default();
    s.lost();
    s.bound(100);
    s.lost();
    assert!(!link(&mut s, 100 + DOWN_FOR_MS));
    s.bound(u64::MAX);
    assert!(link(&mut s, u64::MAX));
}
