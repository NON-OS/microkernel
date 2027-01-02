// NONOS Operating System (AGPL-3.0-or-later)
//! With RTKit running, why the keyboard is not up is told by what the
//! transport sent, took and answered, and no two of these share a code.

use std::cell::Cell;
use std::collections::BTreeSet;

use crate::apple::dchid_pump::{Pump, COMMAND_NS};
use crate::apple::dockchannel::*;
use crate::apple::hid_relay::Relay;
use crate::apple::mtp_state::Reached;
use crate::apple::mtp_state_words::{words, DRIVER_ENDED, DRIVER_UNREAD, WORDS_MAX};
use crate::apple::mtp_why::transport;
use crate::mtp_model::{init, Mtp, KEYBOARD};

/// A FIFO toward MTP with this much room, and nothing from it.
struct Room(Cell<u32>);

impl ChannelRegs for &Room {
    fn read32(&self, r: ChanReg) -> u32 {
        if r == DATA_TX_FREE {
            self.0.get()
        } else {
            0
        }
    }
    fn write32(&self, r: ChanReg, _: u32) {
        if r == DATA_TX32 {
            self.0.set(self.0.get() - 4);
        }
    }
    fn write8(&self, _: ChanReg, _: u8) {}
}

fn at(m: &Mtp) -> Reached {
    transport(&m.start, m.pump())
}

#[test]
fn what_came_before_the_keyboard_is_named_is_told_apart() {
    let mut m = Mtp::default();
    assert_eq!(at(&m), Reached::Running, "nothing came");
    m.garble();
    assert_eq!(at(&m), Reached::Garbled);
    m.event(&[0x43, 0, 1]);
    assert_eq!(at(&m), Reached::Nameless, "one whole packet outweighs those out of form");
    m.event(&init(3, "stm", None));
    assert_eq!(at(&m), Reached::Others);
    m.event(&init(KEYBOARD, "keyboard", None));
    assert_eq!(at(&m), Reached::Enabling);
    m.answer_all();
    assert_eq!(at(&m), Reached::Enabled);
}

#[test]
fn a_refused_enable_and_one_never_answered_are_told_apart() {
    let named = || {
        let mut m = Mtp::default();
        m.event(&init(KEYBOARD, "keyboard", None));
        m
    };
    let mut m = named();
    assert!(m.answer_with(5));
    assert_eq!(at(&m), Reached::NotEnabled);
    let mut m = named();
    m.silence();
    assert_eq!(at(&m), Reached::Unanswered);
    m.event(&[0xf1, KEYBOARD, 0, 0]);
    assert_eq!(at(&m), Reached::Enabled, "ready all the same");
}

#[test]
fn another_interface_that_does_not_answer_is_not_the_keyboard() {
    let mut m = Mtp::default();
    m.event(&init(3, "stm", None));
    m.event(&init(KEYBOARD, "keyboard", None));
    m.silence();
    m.event(&[0xf1, 3, 1, 0]);
    assert!(m.answer_with(5));
    assert_eq!(at(&m), Reached::NotEnabled, "its own enable was refused");
    let mut m = Mtp::with_a_keyboard();
    m.event(&[0xf1, 3, 1, 0]);
    assert_eq!(at(&m), Reached::Enabled);
}

#[test]
fn a_keyboard_ready_with_an_error_is_not_up_until_it_says_it_is() {
    let mut m = Mtp::with_a_keyboard();
    m.event(&[0xf1, KEYBOARD, 1, 0]);
    assert_eq!(at(&m), Reached::Unready);
    m.event(&[0xf1, KEYBOARD, 0, 0]);
    assert_eq!(at(&m), Reached::Enabled);
}

#[test]
fn a_fifo_that_takes_no_command_is_told_until_it_takes_it() {
    let mut m = Mtp::default();
    m.event(&init(KEYBOARD, "keyboard", None));
    m.silence();
    let (fifo, mut pump, mut start) = (Room(Cell::new(4)), Pump::default(), m.start);
    start.send(0, 0x80, &[1]).unwrap();
    let ch = Channel::new(&fifo, 0x800).unwrap();
    let mut step = |now| {
        pump.step(&ch, &mut start, now, |_, _, _| {}, |_| {}).unwrap();
        transport(&start, &pump)
    };
    assert_eq!(step(0), Reached::Unanswered);
    assert_eq!(step(COMMAND_NS - 1), Reached::Unanswered);
    assert_eq!(step(COMMAND_NS), Reached::Untaken);
    assert_eq!(step(2 * COMMAND_NS), Reached::Untaken, "and it stays so");
    fifo.0.set(0x800);
    assert_eq!(step(2 * COMMAND_NS), Reached::Unanswered);
}

#[test]
fn a_relay_says_whether_a_driver_has_read_it() {
    let mut r = Relay::default();
    assert!(!r.was_read());
    r.read_by(7);
    assert!(r.was_read());
}

#[test]
fn each_of_these_has_a_code_of_its_own() {
    use Reached::*;
    let steps = [
        Running, Garbled, Nameless, Others, Named, Enabling, NotEnabled, Unanswered, Untaken,
        Unready,
    ];
    let mut said: Vec<_> = steps.iter().map(|&r| words(r, None).unwrap()).collect();
    said.extend([DRIVER_ENDED, DRIVER_UNREAD]);
    let code = |s: &&'static str| s.rsplit_once(" (").unwrap().1;
    assert_eq!(said.iter().map(code).collect::<BTreeSet<_>>().len(), said.len());
    for s in said {
        assert!(s.len() <= WORDS_MAX && s.starts_with("built-in: "), "{s}");
    }
}
