// NONOS Operating System (AGPL-3.0-or-later)
//! The 48 registers of a SART, each write kept, and one that may be stuck.

use std::cell::{Cell, RefCell};

use crate::apple::aic::Regs;

/// 48 registers; `stuck` keeps the named one as it is.
pub struct Model {
    pub regs: RefCell<[u32; 48]>,
    pub writes: RefCell<Vec<(u32, u32)>>,
    pub stuck: Cell<Option<u32>>,
}

impl Model {
    pub fn new() -> Self {
        Model { regs: RefCell::new([0; 48]), writes: RefCell::default(), stuck: Cell::new(None) }
    }
    pub fn at(&self, offset: u32) -> u32 {
        self.regs.borrow()[offset as usize / 4]
    }
    pub fn set(&self, offset: u32, v: u32) {
        self.regs.borrow_mut()[offset as usize / 4] = v;
    }
}

impl Regs for &Model {
    fn read(&self, offset: u32) -> u32 {
        self.at(offset)
    }
    fn write(&self, offset: u32, value: u32) {
        self.writes.borrow_mut().push((offset, value));
        if self.stuck.get() != Some(offset) {
            self.set(offset, value);
        }
    }
}
