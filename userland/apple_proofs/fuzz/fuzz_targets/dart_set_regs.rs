// NONOS Operating System (AGPL-3.0-or-later)
//! The registers and the page tables of the dart_set target.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use apple_proofs::dart::geometry::{ENTRIES, PAGE};
use apple_proofs::dart::regs::*;
use apple_proofs::dart::table::Tables;
use apple_proofs::dart::unit::DartRegs;

/// Registers that keep what is written to them, read back a fixed geometry,
/// and report the TLB busy while `stuck`.
#[derive(Default)]
pub struct Regs {
    pub r: RefCell<HashMap<Reg, u32>>,
    pub stuck: Cell<bool>,
}

impl DartRegs for &Regs {
    fn read32(&self, r: Reg) -> u32 {
        match r {
            PARAMS3 => (42 << 24) | (36 << 16),
            PARAMS4 => 8,
            TLB_CMD if self.stuck.get() => TLB_CMD_BUSY,
            _ => self.r.borrow().get(&r).copied().unwrap_or(0),
        }
    }
    fn write32(&self, r: Reg, v: u32) {
        self.r.borrow_mut().insert(r, v);
    }
    fn barrier(&self) {}
}

/// Page tables kept by address, at most `.1` more of them, refusing any use
/// of a table once freed.
pub struct Model(pub HashMap<u64, Vec<u64>>, pub usize);

impl Tables for Model {
    fn alloc(&mut self) -> Option<u64> {
        self.1 = self.1.checked_sub(1)?;
        let pa = 0x100_0000_0000 + self.0.len() as u64 * PAGE;
        self.0.insert(pa, vec![0; ENTRIES]);
        Some(pa)
    }
    fn read(&self, t: u64, i: usize) -> u64 {
        assert!(!self.0[&t].is_empty(), "a freed table read");
        self.0[&t][i]
    }
    fn write(&mut self, t: u64, i: usize, e: u64) {
        assert!(!self.0[&t].is_empty(), "a freed table written");
        self.0.get_mut(&t).unwrap()[i] = e;
    }
    fn free(&mut self, t: u64) {
        assert!(!self.0[&t].is_empty(), "a table freed twice");
        self.0.insert(t, Vec::new());
    }
}
