// NONOS Operating System (AGPL-3.0-or-later)
//! A keyboard whose enable failed is asked for once more when STM is ready,
//! whichever of the two came first, and never a third time.

use crate::apple::dchid_start::{Phase, CMD_ENABLE_INTERFACE};
use crate::apple::mtp_state::Reached;
use crate::apple::mtp_why::transport;
use crate::mtp_model::{init, Mtp, KEYBOARD};

const STM: u8 = 3;
const PAD: u8 = 1;
const STM_READY: [u8; 4] = [0xf1, STM, 0, 0];
const ENABLE: [u8; 2] = [CMD_ENABLE_INTERFACE, KEYBOARD];

fn announced(names: &[(u8, &str)]) -> Mtp {
    let mut m = Mtp::default();
    for (i, name) in names {
        m.event(&init(*i, name, None));
    }
    m
}

/// STM enabled; the enable of the keyboard out.
fn with_stm() -> Mtp {
    let mut m = announced(&[(STM, "stm"), (KEYBOARD, "keyboard")]);
    assert!(m.answer());
    m
}

fn asked(m: &mut Mtp) -> usize {
    m.answer_all();
    m.take_sent().iter().filter(|c| **c == ENABLE).count()
}

fn phase(m: &Mtp, i: u8) -> Phase {
    m.start.ifaces[usize::from(i)].unwrap().phase
}

#[test]
fn a_keyboard_refused_or_silent_before_stm_is_ready_is_enabled_after() {
    for silent in [false, true] {
        let mut m = with_stm();
        if silent {
            m.silence();
        } else {
            assert!(m.answer_with(5));
        }
        assert_eq!(phase(&m, KEYBOARD), Phase::Failed);
        m.take_sent();
        m.event(&STM_READY);
        assert_eq!(transport(&m.start, m.pump()), Reached::Enabling);
        assert_eq!(asked(&mut m), 1);
        m.event(&[0xf1, KEYBOARD, 0, 0]);
        assert!(m.keyboard_types());
    }
}

#[test]
fn a_refusal_that_comes_after_stm_is_ready_counts_too() {
    let mut m = with_stm();
    m.event(&STM_READY);
    assert!(m.answer_with(5));
    assert_eq!(asked(&mut m), 2);
    assert_eq!(phase(&m, KEYBOARD), Phase::Enabled);
}

#[test]
fn it_is_asked_twice_and_no_more_and_the_last_end_is_told() {
    let mut m = with_stm();
    m.silence();
    m.event(&STM_READY);
    assert!(m.answer_with(5));
    m.event(&STM_READY);
    assert_eq!(asked(&mut m), 1);
    assert_eq!(transport(&m.start, m.pump()), Reached::NotEnabled, "refused, no more silent");
}

#[test]
fn without_a_ready_stm_it_is_not_asked_again() {
    for ready in [&[0xf1, STM, 1, 0], &[0xf1, PAD, 0, 0]] {
        let mut m = with_stm();
        assert!(m.answer_with(5));
        m.event(&init(PAD, "multi-touch", None));
        m.event(ready);
        assert_eq!(asked(&mut m), 1);
        assert_eq!(phase(&m, KEYBOARD), Phase::Failed);
    }
}

#[test]
fn a_trackpad_that_failed_or_a_keyboard_that_did_not_is_left_alone() {
    let mut m = announced(&[(PAD, "multi-touch"), (STM, "stm"), (KEYBOARD, "keyboard")]);
    assert!(m.answer_with(5));
    m.answer_all();
    m.take_sent();
    m.event(&STM_READY);
    m.answer_all();
    assert!(m.take_sent().is_empty());
    assert_eq!(phase(&m, PAD), Phase::Failed);
}
