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

//! The one file that is not the shipping driver: the register accessor,
//! with the same shape as capsule_driver_i2c_pci/src/regs.rs and every access
//! forwarded to the core the test attached on this thread at that window,
//! so a test can attach one core per controller.

use std::cell::RefCell;

use nonos_i2cmodel::Designware;

thread_local! {
    static CORES: RefCell<Vec<(u64, Designware)>> = const { RefCell::new(Vec::new()) };
}

/// Detaches the core when dropped, so a later test on the same thread finds
/// no controller at that window until it attaches one.
pub struct Attached(u64);

impl Drop for Attached {
    fn drop(&mut self) {
        CORES.with(|c| c.borrow_mut().retain(|(base, _)| *base != self.0));
    }
}

/// The core of the bench's controller, at window 0.
pub fn attach(core: Designware) -> Attached {
    attach_at(0, core)
}

/// A core at the window `base`, for a second controller.
pub fn attach_at(base: u64, core: Designware) -> Attached {
    CORES.with(|c| {
        let mut c = c.borrow_mut();
        c.retain(|(b, _)| *b != base);
        c.push((base, core));
    });
    Attached(base)
}

/// Look at the bench's core. Panics when none is, which is a test bug.
pub fn with<R>(f: impl FnOnce(&mut Designware) -> R) -> R {
    with_at(0, f)
}

/// Look at the core at `base`. Panics when none is, which is a test bug.
pub fn with_at<R>(base: u64, f: impl FnOnce(&mut Designware) -> R) -> R {
    CORES.with(|c| {
        let mut c = c.borrow_mut();
        let core = c.iter_mut().find(|(b, _)| *b == base).expect("no core attached there");
        f(&mut core.1)
    })
}

#[derive(Clone, Copy)]
pub struct Regs {
    base: u64,
    _len: u64,
}

impl Regs {
    /// Safe here, unlike the shipping one: nothing is dereferenced, every
    /// access goes to the core attached on this thread.
    pub const fn new(base: u64, len: u64) -> Self {
        Self { base, _len: len }
    }

    pub fn read32(&self, offset: u64) -> u32 {
        with_at(self.base, |core| core.read32(offset))
    }

    pub fn write32(&self, offset: u64, value: u32) {
        with_at(self.base, |core| core.write32(offset, value))
    }
}
