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
//! reports a stuck TLB rather than waiting on it past its bound, and hands
//! an unmapped page back only once every stream on its space was flushed.

#![no_main]

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use apple_proofs::dart::geometry::{ENTRIES, PAGE};
use apple_proofs::dart::pte::Access;
use apple_proofs::dart::regs::{stream_of, Reg, TCR_TRANSLATE_ENABLE, TLB_CMD, WINDOW_LEN};
use apple_proofs::dart::table::{Space, Tables};
use apple_proofs::dart::unit::{Dart, DartError, DartRegs};
use libfuzzer_sys::fuzz_target;

struct Scripted<'a> {
    data: RefCell<&'a [u8]>,
    writes: Cell<usize>,
    ttbr_written: RefCell<Vec<u8>>,
    barrier: Cell<bool>,
    flushed: RefCell<Vec<u8>>,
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
    fn free(&mut self, t: u64) {
        self.0.insert(t, Vec::new());
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((ops, regs_data)) = data.split_at_checked(data.len().min(16)) else { return };
    let regs = Scripted {
        data: RefCell::new(regs_data),
        writes: Cell::new(0),
        ttbr_written: RefCell::default(),
        barrier: Cell::new(false),
        flushed: RefCell::default(),
    };
    let mut dart = match Dart::reset(&regs) {
        Ok(d) => d,
        Err(DartError::Locked) => return assert_eq!(regs.writes.get(), 0),
        Err(_) => return,
    };
    let mut m = Model(HashMap::new());
    let space = Space::new(dart.geometry, &mut m).unwrap();
    let mut on_space = [false; 256];
    let rw = Access { read: true, write: true, cached: true };
    for (n, &op) in ops.iter().enumerate() {
        regs.ttbr_written.borrow_mut().clear();
        let sid = op >> 3;
        match op & 7 {
            0 | 4 => {
                // A failed attach may leave the stream on the space: count it.
                let ok = dart.attach(sid, &space).is_ok();
                on_space[usize::from(sid)] |= ok || u32::from(sid) < dart.geometry.streams;
            }
            1 => {
                if dart.detach(sid).is_ok() {
                    on_space[usize::from(sid)] = false;
                }
            }
            2 => drop(dart.flush(sid)),
            3 => drop(dart.fault()),
            _ => {
                let iova = n as u64 * PAGE;
                if space.map(&mut m, iova, 0x9_0000_0000, rw).is_err() {
                    continue;
                }
                let stale = space.unmap(&mut m, iova).unwrap();
                regs.flushed.borrow_mut().clear();
                if dart.retire(stale).is_ok() {
                    let flushed = regs.flushed.borrow();
                    for s in (0..=255u8).filter(|&s| on_space[usize::from(s)]) {
                        assert!(flushed.contains(&s), "page back with stream {s} unflushed");
                    }
                }
            }
        }
    }
});
