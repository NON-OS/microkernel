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

//! A DockChannel config and data windows as `dockchannel::ChannelRegs`:
//! registers the kernel mapped as device memory for itself alone
//! (`memory::mmio`) and keeps for as long as the channel is used. Every
//! access is checked against the registers' extent in its window, so no
//! register value, however made, reaches past it: one that would is read
//! as 0 and written nowhere.

use core::ptr::{read_volatile, write_volatile};

use super::dockchannel::{ChanReg, ChannelRegs, CONFIG_LEN, DATA_LEN};
use crate::arch::aarch64::mmu::pointer::mapped;

#[derive(Clone, Copy, Debug)]
pub struct ChannelWindow {
    config: u64,
    data: u64,
}

impl ChannelWindow {
    /// The windows mapped at virtual `config` and `data`, each at least as
    /// long as its registers; None if either is shorter or misaligned.
    ///
    /// # Safety
    ///
    /// `config` and `data` map `config_len` and `data_len` bytes of the
    /// DockChannel registers as device memory for as long as any copy of
    /// the returned value is used.
    pub unsafe fn new(config: (u64, u64), data: (u64, u64)) -> Option<Self> {
        let ok = config.1 >= CONFIG_LEN
            && data.1 >= DATA_LEN
            && config.0.is_multiple_of(4)
            && data.0.is_multiple_of(4);
        ok.then_some(Self { config: config.0, data: data.0 })
    }

    /// The virtual address of the register, if it lies wholly in its window.
    fn at(&self, r: ChanReg, width: u64) -> Option<u64> {
        let (va, len) = if r.data { (self.data, DATA_LEN) } else { (self.config, CONFIG_LEN) };
        let inside =
            r.offset.is_multiple_of(width) && r.offset.checked_add(width).is_some_and(|e| e <= len);
        inside.then_some(va + r.offset)
    }
}

impl ChannelRegs for ChannelWindow {
    fn read32(&self, r: ChanReg) -> u32 {
        let Some(va) = self.at(r, 4) else { return 0 };
        // SAFETY: `at` holds the register 4-byte aligned and inside a window
        // `new` contract maps as the device memory of the DockChannel.
        unsafe { read_volatile(mapped::<u32>(va, 0)) }
    }

    fn write32(&self, r: ChanReg, value: u32) {
        let Some(va) = self.at(r, 4) else { return };
        // SAFETY: `at` holds the register 4-byte aligned and inside a window
        // `new` contract maps as the device memory of the DockChannel.
        unsafe { write_volatile(mapped::<u32>(va, 0), value) }
    }

    fn write8(&self, r: ChanReg, value: u8) {
        let Some(va) = self.at(r, 4) else { return };
        // SAFETY: `at` holds the register inside a window `new` contract
        // maps as the device memory of the DockChannel; TX8 takes a byte store.
        unsafe { write_volatile(mapped::<u8>(va, 0), value) }
    }
}
