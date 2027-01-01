// NONOS Operating System (AGPL-3.0-or-later)
//! The HID transport of MTP over a DockChannel that is gone: a step ends
//! whatever the FIFO says it holds.

use std::cell::{Cell, RefCell};

use crate::apple::dchid_pump::Pump;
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
