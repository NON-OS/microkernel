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

//! A 16-bit register write, over memory or I/O ports.

use super::io::RegIo;
use super::pio_write::pio_write;
use super::regs_type::Regs;

impl Regs {
    pub fn w16(self, offset: usize, value: u16) {
        match self.io {
            RegIo::Mmio(m) => {
                // Every store to DMA memory before it reaches the device
                // first, as libc's own accessors order a write.
                nonos_libc::dma_wmb();
                m.w16(offset, value)
            }
            RegIo::Pio(grant) => pio_write(grant, offset, 2, value as u32),
        }
    }
}
