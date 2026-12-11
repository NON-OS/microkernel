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

//! One t8110 DART over registers that answer anything, driven by any
//! sequence of attaches, detaches, flushes and fault reads: it never
//! panics, never writes past its window, writes nothing to a DART that
//! reads locked, turns the translation of a stream on only after writing its
//! TTBR in the same attach, issues every TLB command after a store barrier,
//! and reports a stuck TLB rather than waiting on it past its bound.

#![no_main]

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use apple_proofs::dart::geometry::{ENTRIES, PAGE};
use apple_proofs::dart::regs::{stream_of, Reg, TCR_TRANSLATE_ENABLE, TLB_CMD, WINDOW_LEN};
use apple_proofs::dart::table::{Space, Tables};
use apple_proofs::dart::unit::{Dart, DartError, DartRegs};
use libfuzzer_sys::fuzz_target;

struct Scripted<'a> {
    data: RefCell<&'a [u8]>,
    writes: Cell<usize>,
    ttbr_written: RefCell<Vec<u8>>,
    barrier: Cell<bool>,
}

impl DartRegs for &Scripted<'_> {
    fn read32(&self, r: Reg) -> u32 {
        assert!(r.offset() % 4 == 0 && r.offset() + 4 <= WINDOW_LEN);
        let mut d = self.data.borrow_mut();
        let mut v = [0u8; 4];
        let k = d.len().min(4);
        v[..k].copy_from_slice(&d[..k]);
        *d = &d[k..];
        u32::from_le_bytes(v)
    }

    fn write32(&self, r: Reg, value: u32) {
        assert!(r.offset() % 4 == 0 && r.offset() + 4 <= WINDOW_LEN, "{r:?} past the window");
        self.writes.set(self.writes.get() + 1);
        if r == TLB_CMD {
            assert!(self.barrier.get(), "a TLB command with no store barrier before it");
        }
        self.barrier.set(false);
        match stream_of(r) {
            Some((false, sid)) => self.ttbr_written.borrow_mut().push(sid),
            Some((true, sid)) if value & TCR_TRANSLATE_ENABLE != 0 => {
                assert!(self.ttbr_written.borrow().contains(&sid), "TCR before TTBR");
            }
            _ => {}
        }
    }

    fn barrier(&self) {
        self.barrier.set(true);
    }
}

struct Model(HashMap<u64, Vec<u64>>);

impl Tables for Model {
    fn alloc(&mut self) -> Option<u64> {
        let pa = 0x8_0000_0000 + self.0.len() as u64 * PAGE;
        self.0.insert(pa, vec![0; ENTRIES]);
        Some(pa)
    }
    fn read(&self, t: u64, i: usize) -> u64 {
        self.0[&t][i]
    }
    fn write(&mut self, t: u64, i: usize, e: u64) {
        self.0.get_mut(&t).unwrap()[i] = e;
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((ops, regs_data)) = data.split_at_checked(data.len().min(16)) else { return };
    let regs = Scripted {
        data: RefCell::new(regs_data),
        writes: Cell::new(0),
        ttbr_written: RefCell::default(),
        barrier: Cell::new(false),
    };
    let dart = match Dart::reset(&regs) {
        Ok(d) => d,
        Err(DartError::Locked) => return assert_eq!(regs.writes.get(), 0),
        Err(_) => return,
    };
    let mut m = Model(HashMap::new());
    let space = Space::new(dart.geometry, &mut m).unwrap();
    for &op in ops {
        regs.ttbr_written.borrow_mut().clear();
        let sid = op >> 2;
        let _ = match op & 3 {
            0 => dart.attach(sid, &space),
            1 => dart.detach(sid),
            2 => dart.flush(sid),
            _ => Ok(drop(dart.fault())),
        };
    }
});
