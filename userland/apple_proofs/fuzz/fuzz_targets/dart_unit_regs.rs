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

//! The scripted registers and the page tables of the dart_unit target.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use apple_proofs::dart::geometry::{ENTRIES, PAGE};
use apple_proofs::dart::regs::{stream_of, Reg, TCR_TRANSLATE_ENABLE, TLB_CMD, WINDOW_LEN};
use apple_proofs::dart::table::Tables;
use apple_proofs::dart::unit::DartRegs;

/// Registers that answer the next bytes of the input, and what the DART
/// wrote to them, for the checks the writes make.
pub struct Scripted<'a> {
    pub data: RefCell<&'a [u8]>,
    pub writes: Cell<usize>,
    pub ttbr_written: RefCell<Vec<u8>>,
    pub barrier: Cell<bool>,
    pub flushed: RefCell<Vec<u8>>,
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
            self.flushed.borrow_mut().push((value & 0xff) as u8);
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

/// Page tables kept in a map: every page the DART is given, by address.
pub struct Model(pub HashMap<u64, Vec<u64>>);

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
    fn free(&mut self, t: u64) {
        self.0.insert(t, Vec::new());
    }
}
