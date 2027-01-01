// NONOS Operating System (AGPL-3.0-or-later)
//! The keyboard is enabled and types whatever becomes of STM, and an interface
//! that says it is ready with an error is said and not counted as ready.

use crate::apple::dchid_start::{Phase, CMD_ENABLE_INTERFACE};
use crate::mtp_model::{init, Mtp, KEYBOARD};

const STM: u8 = 3;
const ENABLE: [u8; 2] = [CMD_ENABLE_INTERFACE, KEYBOARD];

/// The keyboard says it is ready; it was asked for once, and types.
fn types(mut m: Mtp, mut sent: Vec<Vec<u8>>) -> Mtp {
    m.answer_all();
    sent.extend(m.take_sent());
    assert_eq!(sent.iter().filter(|c| **c == ENABLE).count(), 1);
    m.event(&[0xf1, KEYBOARD, 0, 0]);
    assert!(m.keyboard_types());
    m
}

fn with_stm_first() -> Mtp {
    let mut m = Mtp::default();
    m.event(&init(STM, "stm", None));
    m.event(&init(KEYBOARD, "keyboard", None));
    m
}

fn phase(m: &Mtp, i: u8) -> Phase {
    m.start.ifaces[usize::from(i)].unwrap().phase
}

#[test]
fn without_stm_or_with_it_late_the_keyboard_is_enabled() {
    let mut m = Mtp::default();
    m.event(&init(KEYBOARD, "keyboard", None));
    let mut m = types(m, vec![]);
    m.event(&init(STM, "stm", None));
    assert_eq!(m.take_sent(), [[CMD_ENABLE_INTERFACE, STM]]);
    assert!(m.keyboard_types());
}

#[test]
fn stm_refused_or_silent_leaves_the_keyboard_its_enable() {
    let mut m = with_stm_first();
    assert!(m.answer_with(5));
    assert_eq!(phase(&m, STM), Phase::Failed);
    types(m, vec![]);
    let mut m = with_stm_first();
    m.silence();
    assert_eq!(phase(&m, STM), Phase::Failed);
    types(m, vec![]);
}

#[test]
fn stm_ready_with_an_error_is_said_and_not_ready() {
    for (status, stm) in
        [([0, 0], Phase::Ready), ([1, 0], Phase::Enabled), ([0, 1], Phase::Enabled)]
    {
        let mut m = with_stm_first();
        let sent = m.take_sent();
        m.event(&[0xf1, STM, status[0], status[1]]);
        let m = types(m, sent);
        assert_eq!(phase(&m, STM), stm);
        let said: Vec<_> = m.said.iter().map(|n| (n.kind, n.iface, n.status, n.dropped)).collect();
        let error = (0xf1, Some(STM), Some(u16::from_le_bytes(status)), false);
        assert_eq!(said, if stm == Phase::Ready { vec![] } else { vec![error] });
    }
}
