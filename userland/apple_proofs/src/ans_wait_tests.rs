// NONOS Operating System (AGPL-3.0-or-later)
//! What the ANS is given while a start waits: the time its own CAP says to
//! be ready in, and an ear for RTKit, whose crash ends the wait at once.

use crate::ans_model::{Break, Machine};
use crate::ans_start_tests::{begin, T8132};
use crate::apple::ans_start::{Phase, Step, Undo, Why, READY_UNIT_MS};
use crate::apple::rtkit_session::SessionError;

#[test]
fn it_is_given_the_time_its_cap_says_to_be_ready() {
    let m = Machine::default();
    let (mut a, mut now) = (begin(&m, T8132), 0);
    m.broken.set(Some(Break::NeverReady));
    while a.phase() != Phase::Up(Step::Ready) {
        now += 1;
        a.advance(now);
    }
    // CAP.TO of the model is 2.
    assert_eq!(a.advance(now + 2 * READY_UNIT_MS - 1), Phase::Up(Step::Ready));
    assert!(matches!(a.advance(now + 2 * READY_UNIT_MS), Phase::Undoing(_)));
}

#[test]
fn a_crash_while_a_step_waits_ends_it_at_once() {
    for (broken, step) in
        [(Break::NoBootStatus, Step::BootStatus), (Break::NeverReady, Step::Ready)]
    {
        let m = Machine::default();
        let (mut a, mut now) = (begin(&m, T8132), 0);
        m.broken.set(Some(broken));
        while a.phase() != Phase::Up(step) {
            now += 1;
            a.advance(now);
        }
        m.crash();
        let ended = (0..8).find(|_| !matches!(a.advance(now), Phase::Up(_)));
        assert!(ended.is_some(), "{step:?} waited on");
        let mut undone = vec![a.phase()];
        while a.phase() != Phase::Down {
            now += 1;
            a.advance(now);
            undone.push(a.phase());
        }
        assert!(!undone.contains(&Phase::Undoing(Undo::Sleep)), "nothing is asked of it");
        let why = a.ended().unwrap().why;
        assert_eq!(why, Why::Rtkit(SessionError::Crashed), "{step:?}");
    }
}
