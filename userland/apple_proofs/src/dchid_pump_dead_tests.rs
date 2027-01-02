// NONOS Operating System (AGPL-3.0-or-later)
//! The HID transport of MTP over a DockChannel that is gone or stuck: a step
//! ends whatever the FIFO says it holds, and a command the FIFO never took
//! whole fails as one never answered does.

use std::cell::{Cell, RefCell};

use crate::apple::dchid_pump::{Pump, COMMAND_NS};
use crate::apple::dchid_start::Start;
use crate::apple::dockchannel::*;

/// A window where every register reads as `word`, but for the room toward
/// the coprocessor.
struct Window {
    word: u32,
    room: Cell<u32>,
    reads: Cell<u32>,
    out: RefCell<Vec<u8>>,
}

impl Window {
    fn new(word: u32, room: u32) -> Self {
        Window { word, room: Cell::new(room), reads: Cell::new(0), out: RefCell::default() }
    }
}

impl ChannelRegs for &Window {
    fn read32(&self, r: ChanReg) -> u32 {
        self.reads.set(self.reads.get() + 1);
        assert!(self.reads.get() < 10_000, "a step that does not end");
        if r == DATA_TX_FREE {
            self.room.get()
        } else {
            self.word
        }
    }
    fn write32(&self, r: ChanReg, v: u32) {
        if r == DATA_TX32 {
            self.room.set(self.room.get() - 4);
            self.out.borrow_mut().extend(v.to_le_bytes());
        }
    }
    fn write8(&self, _: ChanReg, v: u8) {
        self.out.borrow_mut().push(v);
    }
}

#[test]
fn a_step_ends_when_every_register_reads_all_ones() {
    let w = Window::new(u32::MAX, 0);
    let ch = Channel::new(&w, 0x800).unwrap();
    let (mut pump, mut s) = (Pump::default(), Start::default());
    for n in 1..=3 {
        assert_eq!(pump.step(&ch, &mut s, 0, |_, _, _| {}, |_| {}), Ok(true));
        assert_eq!(pump.refused, n, "one header refused a step");
    }
}

#[test]
fn a_command_the_fifo_never_takes_whole_fails_and_the_next_goes_out_behind_it() {
    let w = Window::new(0, 8);
    let ch = Channel::new(&w, 0x800).unwrap();
    let (mut pump, mut s) = (Pump::default(), Start::default());
    let mut step = |s: &mut Start, now| pump.step(&ch, s, now, |_, _, _| {}, |_| {}).unwrap();
    s.send(3, 0x81, &[0xd9]).unwrap();
    step(&mut s, 0);
    step(&mut s, COMMAND_NS - 1);
    assert_eq!((w.out.borrow().len(), s.answered()), (8, None), "a part went, and it waits");
    step(&mut s, COMMAND_NS);
    assert!(s.answered().is_some_and(|a| !a.ok), "it failed");
    s.send(3, 0x81, &[0xda]).unwrap();
    step(&mut s, COMMAND_NS);
    assert_eq!(w.out.borrow().len(), 8, "nothing goes in the middle of a packet");
    w.room.set(0x800);
    step(&mut s, COMMAND_NS);
    step(&mut s, COMMAND_NS);
    let out = w.out.borrow();
    let (first, second) = out.split_at(out.len() / 2);
    assert_eq!((first[16], second[16]), (0xd9, 0xda), "the first packet whole, then the second");
    assert_eq!((first[4], second[4]), (0, 1), "each with a sequence of its own");
}

#[test]
fn a_command_taken_late_still_has_a_second_for_its_answer() {
    let w = Window::new(0, 8);
    let ch = Channel::new(&w, 0x800).unwrap();
    let (mut pump, mut s) = (Pump::default(), Start::default());
    let mut step = |s: &mut Start, now| pump.step(&ch, s, now, |_, _, _| {}, |_| {}).unwrap();
    s.send(3, 0x81, &[0xd9]).unwrap();
    step(&mut s, 0);
    w.room.set(0x800);
    let whole = COMMAND_NS - 1;
    step(&mut s, whole);
    step(&mut s, whole + COMMAND_NS - 1);
    assert_eq!(s.answered(), None, "it waits");
    step(&mut s, whole + COMMAND_NS);
    assert!(s.answered().is_some_and(|a| !a.ok));
}
