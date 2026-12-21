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

//! The mapped register window: 8-, 16- and 32-bit reads and writes at an
//! offset from its base.

#[derive(Clone, Copy)]
pub struct Regs {
    base: u64,
}

impl Regs {
    pub const fn new(base: u64) -> Self {
        Self { base }
    }

    /// # Safety
    ///
    /// The window is mapped and holds a byte register at `off` (`crate::regs`).
    pub unsafe fn r8(self, off: u32) -> u8 {
        nonos_libc::mmio_read8((self.base + off as u64) as usize)
    }

    /// # Safety
    ///
    /// The window is mapped and holds a 16-bit register at `off`, aligned to
    /// its width (`crate::regs`).
    pub unsafe fn r16(self, off: u32) -> u16 {
        nonos_libc::mmio_read16((self.base + off as u64) as usize)
    }

    /// # Safety
    ///
    /// The window is mapped and holds a 32-bit register at `off`, aligned to
    /// its width (`crate::regs`).
    pub unsafe fn r32(self, off: u32) -> u32 {
        nonos_libc::mmio_read32((self.base + off as u64) as usize)
    }

    /// # Safety
    ///
    /// The window is mapped and holds a 32-bit register at `off`, aligned to
    /// its width (`crate::regs`).
    pub unsafe fn w32(self, off: u32, value: u32) {
        nonos_libc::mmio_write32((self.base + off as u64) as usize, value);
    }

    /// # Safety
    ///
    /// The window is mapped and holds a byte register at `off` (`crate::regs`).
    pub unsafe fn w8(self, off: u32, value: u8) {
        nonos_libc::mmio_write8((self.base + off as u64) as usize, value);
    }

    /// # Safety
    ///
    /// The window is mapped and holds a 16-bit register at `off`, aligned to
    /// its width (`crate::regs`).
    pub unsafe fn w16(self, off: u32, value: u16) {
        nonos_libc::mmio_write16((self.base + off as u64) as usize, value);
    }
}
