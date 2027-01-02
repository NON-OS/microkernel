// NONOS Operating System (AGPL-3.0-or-later)
//! What tells a device gone: its failed transfers, and the looks it did
//! not answer, each ended by what ends it.

use crate::nnet::Stats;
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

#[test]
fn after_a_loss_the_link_reads_down_to_both_askers_of_a_pass() {
    let mut s = Stats::default();
    assert!(s.link(true), "no loss, nothing owed");
    s.lost();
    assert_eq!([(); 3].map(|()| s.link(true)), [false, false, true]);
    s.lost();
    assert_eq!([(); 3].map(|()| s.link(false)), [false; 3]);
    assert!(s.link(true), "answers with no device count too");
}
