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

//! `Plic::is_pending`: whether the bit of a source is set in the pending words.

use core::ptr::read_volatile;

use super::{address, Plic, PlicResult};

impl Plic {
    pub fn is_pending(&self, irq: u32) -> PlicResult<bool> {
        address::valid_irq(irq)?;
        // SAFETY: the PLIC window (init_plic contract), at the pending word
        // holding `irq` (irq checked); aligned u32, and the read has no effect.
        let value = unsafe { read_volatile(address::pending(self.base(), irq) as *const u32) };
        Ok((value & (1 << (irq % 32))) != 0)
    }
}
