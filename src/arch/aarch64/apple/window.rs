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

//! An AIC window as `aic::Regs`: 32-bit registers in a boot device window,
//! mapped Device-nGnRnE by `mmu::boot_devices` before the AIC is probed.

use core::ptr::{read_volatile, write_volatile};

use super::aic::Regs;
use crate::arch::aarch64::mmu::pointer::device;

#[derive(Clone, Copy)]
pub struct Window {
    base: u64,
}

impl Window {
    /// The window at physical `base`. Only bases `map_devices` mapped are
    /// handed here: the AIC `core` and `event` windows from `BootInfo`.
    pub const fn new(base: u64) -> Self {
        Self { base }
    }
}

impl Regs for Window {
    fn read(&self, offset: u32) -> u32 {
        // SAFETY: `base` is one of the windows of the AIC, mapped as device memory
        // for the lifetime of the kernel, and `Aic::probe` refused the AIC unless
        // every offset it uses lies inside the window the tree gave.
        unsafe { read_volatile(device::<u32>(self.base, u64::from(offset))) }
    }

    fn write(&self, offset: u32, value: u32) {
        // SAFETY: the same window and bounds as for `read`.
        unsafe { write_volatile(device::<u32>(self.base, u64::from(offset)), value) }
    }
}
