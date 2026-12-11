// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The ASC mailbox over registers that answer anything: whatever the two
//! control registers and the receive words say, it never writes a message
//! while the FIFO toward the coprocessor reads full, never reads a receive
//! word while the FIFO from it reads empty, writes the first word before
//! the second, and reports two words as a message exactly when the second
//! names an endpoint.

#![no_main]

use std::cell::{Cell, RefCell};

use apple_proofs::apple::asc_mailbox::*;
use apple_proofs::apple::rtkit::Message;
use libfuzzer_sys::fuzz_target;

struct Scripted<'a> {
    data: RefCell<&'a [u8]>,
    full: Cell<bool>,
    empty: Cell<bool>,
    sent0: Cell<bool>,
    writes: Cell<u32>,
}

impl Scripted<'_> {
    fn take(&self, n: usize) -> u64 {
        let mut d = self.data.borrow_mut();
        let mut v = [0u8; 8];
        let k = n.min(d.len());
        v[..k].copy_from_slice(&d[..k]);
        *d = &d[k..];
        u64::from_le_bytes(v)
    }
}

impl AscRegs for &Scripted<'_> {
    fn read32(&self, offset: AscReg) -> u32 {
        let v = self.take(4) as u32;
        match offset {
            A2I_CONTROL => self.full.set(v & CONTROL_FULL != 0),
            I2A_CONTROL => self.empty.set(v & CONTROL_EMPTY != 0),
            _ => panic!("read32 at {offset:?}"),
        }
        v
    }

    fn read64(&self, offset: AscReg) -> u64 {
        assert!(!self.empty.get(), "a receive word read while empty");
        assert!(offset == I2A_RECV0 || offset == I2A_RECV1);
        self.take(8)
    }

    fn write64(&self, offset: AscReg, _: u64) {
        assert!(!self.full.get(), "a message written while full");
        match offset {
            A2I_SEND0 => self.sent0.set(true),
            A2I_SEND1 => assert!(self.sent0.replace(false), "SEND1 before SEND0"),
            _ => panic!("write64 at {offset:?}"),
        }
        self.writes.set(self.writes.get() + 1);
    }

    fn barrier(&self) {}
}

fuzz_target!(|data: &[u8]| {
    let Some((&ops, rest)) = data.split_first() else { return };
    let regs = Scripted {
        data: RefCell::new(rest),
        full: Cell::new(false),
        empty: Cell::new(false),
        sent0: Cell::new(false),
        writes: Cell::new(0),
    };
    let mbox = Mailbox::new(&regs);
    for bit in 0..8 {
        if ops & (1 << bit) != 0 {
            let before = regs.writes.get();
            let sent = mbox.send(Message { endpoint: bit, payload: u64::from(bit) });
            assert_eq!(sent.is_ok(), regs.writes.get() == before + 2);
        } else if let Some(r) = mbox.recv() {
            match r {
                Received::Message(m) => assert!(u32::from(m.endpoint) <= 0xff),
                Received::NotAMessage { second, .. } => assert!(second > 0xff),
            }
        }
    }
});
