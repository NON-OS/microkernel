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

//! RTSOFF: where the runtime registers start.

use crate::constants::RTSOFF;
use crate::regs::mmio_read32;
pub fn rtsoff(mmio_base: u64) -> u64 {
    // SAFETY: `mmio_base` starts the mapped window, and the capability registers are its first 32
    // bytes.
    (unsafe { mmio_read32(mmio_base + RTSOFF) } & !0x1F) as u64
}
