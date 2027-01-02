// NONOS Operating System (AGPL-3.0-or-later)
//! Commands behind a packet the FIFO never takes whole fail too, each in its
//! turn, and the trackpad that asked for one ends.

use std::cell::{Cell, RefCell};

use crate::apple::dchid_pad::{Pad, PadOff, Told, NAME};
use crate::apple::dchid_pump::{Pump, COMMAND_NS};
use crate::apple::dchid_start::{Iface, Phase, Start};
use crate::apple::dockchannel::*;

/// An empty FIFO from MTP, and `room` bytes of room toward it.
#[derive(Default)]
struct Fifo {
    room: Cell<u32>,
    out: RefCell<Vec<u8>>,
}

impl ChannelRegs for &Fifo {
    fn read32(&self, r: ChanReg) -> u32 {
        if r == DATA_TX_FREE {
            self.room.get()
        } else {
            0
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

fn round(f: &Fifo, pump: &mut Pump, s: &mut Start, now: u64) {
    let ch = Channel::new(f, 0x800).unwrap();
    pump.step(&ch, s, now, |_, _, _| {}, |_| {}).unwrap();
}

#[test]
fn a_command_behind_a_stuck_one_fails_and_its_sequence_is_kept() {
    let (f, mut pump, mut s) = (Fifo::default(), Pump::default(), Start::default());
    f.room.set(8);
    s.send(3, 0x81, &[1]).unwrap();
    round(&f, &mut pump, &mut s, 0);
    s.send(3, 0x81, &[2]).unwrap();
    round(&f, &mut pump, &mut s, COMMAND_NS);
    assert!(s.answered().is_some_and(|a| !a.ok), "the one that is stuck");
    round(&f, &mut pump, &mut s, 2 * COMMAND_NS - 1);
    assert_eq!((s.answered(), s.idle()), (None, false));
    round(&f, &mut pump, &mut s, 2 * COMMAND_NS);
    assert!(s.answered().is_some_and(|a| !a.ok), "the one behind it");
    assert!(s.idle());
    assert_eq!(f.out.borrow().len(), 8, "nothing went in the middle of a packet");
    f.room.set(0x800);
    s.send(3, 0x81, &[3]).unwrap();
    (0..2).for_each(|_| round(&f, &mut pump, &mut s, 2 * COMMAND_NS));
    let out = f.out.borrow();
    let (first, next) = out.split_at(out.len() / 2);
    assert_eq!((first[16], next[16]), (1, 3));
    assert_eq!((first[4], next[4]), (0, 1), "MTP never saw the second");
}

#[test]
fn a_trackpad_behind_a_stuck_command_ends() {
    let (f, mut pump, mut s) = (Fifo::default(), Pump::default(), Start::default());
    s.send(3, 0x81, &[1]).unwrap();
    (0..2).for_each(|n| round(&f, &mut pump, &mut s, n * COMMAND_NS));
    let mut name = [0; 16];
    name[..NAME.len()].copy_from_slice(NAME);
    s.ifaces[1] = Some(Iface { name, name_len: NAME.len(), phase: Phase::Enabled, gpio: None });
    let mut pad = Pad::default();
    // The FIFO took nothing for more than a second by then.
    assert_eq!(pad.step(&mut s, 0, |_| Ok::<_, ()>((0x1000, 64))), Told::Nothing);
    assert!(!s.idle());
    round(&f, &mut pump, &mut s, 2 * COMMAND_NS);
    assert_eq!(pad.step(&mut s, 0, |_| Err(())), Told::Off(PadOff::NotLoaded));
}
