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

//! `Plic` per-context registers: set the threshold of a hart, and claim and
//! complete interrupts through its claim register.

use core::ptr::{read_volatile, write_volatile};

use super::{address, Plic, PlicResult};

impl Plic {
    pub fn set_threshold(&self, hart: usize, threshold: u8) -> PlicResult<()> {
        address::valid_hart(hart)?;
        // SAFETY: the PLIC window (init_plic contract), at the hart
        // threshold register (hart below MAX_HARTS); aligned u32.
        unsafe {
            write_volatile(address::threshold(self.base(), hart) as *mut u32, threshold as u32);
        }
        Ok(())
    }

    pub fn claim(&self, hart: usize) -> PlicResult<Option<u32>> {
        address::valid_hart(hart)?;
        // SAFETY: the PLIC window (init_plic contract), at the hart
        // claim register (hart checked); the read claims the interrupt.
        let irq = unsafe { read_volatile(address::claim(self.base(), hart) as *const u32) };
        if irq == 0 {
            Ok(None)
        } else {
            address::valid_irq(irq)?;
            Ok(Some(irq))
        }
    }

    pub fn complete(&self, hart: usize, irq: u32) -> PlicResult<()> {
        address::valid_irq(irq)?;
        address::valid_hart(hart)?;
        // SAFETY: the PLIC window (init_plic contract), at the hart
        // claim register (hart checked); the write completes `irq`.
        unsafe {
            write_volatile(address::claim(self.base(), hart) as *mut u32, irq);
        }
        Ok(())
    }
}
