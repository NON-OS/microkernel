// NONOS Operating System (AGPL-3.0-or-later)
//! The coprocessor of the SSD on its way down: one that crashed or
//! never ran is not waited for, and a power state is asked for once.

use crate::ans_model::{Break, Machine};
use crate::ans_start_tests::{begin, live, settle, T8132};
use crate::apple::ans_start::{Phase, Undo, Why};

/// The management message that says its power state is on.
const STATE: (u64, u64) = (7 << 52 | 0x20, 0);

#[test]
fn a_drive_that_cannot_answer_is_not_waited_for() {
    let m = Machine::default();
    let (mut crashed, now) = live(&m, None);
    m.crash();
    assert!(crashed.poll(now).is_err());
    let m = Machine::default();
    let never_ran = begin(&m, T8132);
    m.broken.set(Some(Break::ResetHold));
    for mut a in [crashed, never_ran] {
        assert!((0..9).any(|_| a.advance(now) == Phase::Down), "it waits for no answer");
    }
}

#[test]
fn a_power_state_is_asked_for_once_however_late_the_answer() {
    let m = Machine::default();
    let (mut a, mut now) = live(&m, None);
    a.stop(now);
    while a.phase() != Phase::Undoing(Undo::Quiesce) {
        now += 1;
        a.advance(now);
    }
    // What it said before stands ahead of the answer.
    m.to_ap.borrow_mut().extend([STATE; 5]);
    assert_eq!(settle(&mut a, &mut now), Phase::Down);
    assert_eq!(a.ended().map(|e| (e.why, e.kept)), Some((Why::Asked, 0)));
    assert!(m.to_ap.borrow().is_empty(), "an answer to a second asking is left");
}
