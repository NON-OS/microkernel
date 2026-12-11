// NONOS Operating System (AGPL-3.0-or-later)
//! A model of the registers of one t8110 DART, logging each write and store
//! barrier, with the parameters and access the unit tests use.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use crate::dart::pte::Access;
use crate::dart::regs::*;
use crate::dart::unit::DartRegs;

/// What the model logs: a register write, or a store barrier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Write(Reg, u32),
    Barrier,
}

pub struct Regs {
    r: RefCell<HashMap<Reg, u32>>,
    pub log: RefCell<Vec<Op>>,
    /// Reads of TLB_CMD that still say busy after each flush.
    pub busy_reads: Cell<u32>,
    left: Cell<u32>,
}

impl Regs {
    pub fn new(params3: u32, streams: u32) -> Self {
        let r = RefCell::new(HashMap::from([(PARAMS3, params3), (PARAMS4, streams)]));
        Regs { r, log: RefCell::default(), busy_reads: Cell::new(2), left: Cell::new(0) }
    }

    pub fn get(&self, r: Reg) -> u32 {
        self.r.borrow().get(&r).copied().unwrap_or(0)
    }

    pub fn set(&self, r: Reg, v: u32) {
        self.r.borrow_mut().insert(r, v);
    }

    pub(crate) fn writes(&self) -> Vec<(Reg, u32)> {
        let log = self.log.borrow();
        log.iter()
            .filter_map(|o| if let Op::Write(r, v) = *o { Some((r, v)) } else { None })
            .collect()
    }
}

impl DartRegs for &Regs {
    fn read32(&self, r: Reg) -> u32 {
        if r == TLB_CMD {
            let left = self.left.get();
            self.left.set(left.saturating_sub(1));
            return if left > 0 { TLB_CMD_BUSY } else { 0 };
        }
        self.get(r)
    }

    fn write32(&self, r: Reg, value: u32) {
        self.log.borrow_mut().push(Op::Write(r, value));
        match r {
            TLB_CMD => self.left.set(self.busy_reads.get()),
            ERROR => self.set(ERROR, self.get(ERROR) & !value),
            _ => self.set(r, value),
        }
    }

    fn barrier(&self) {
        self.log.borrow_mut().push(Op::Barrier);
    }
}

pub(crate) const P3_36: u32 = (42 << 24) | (36 << 16);
pub(crate) const P3_42: u32 = (42 << 24) | (42 << 16);
pub(crate) const RW: Access = Access { read: true, write: true, cached: true };
