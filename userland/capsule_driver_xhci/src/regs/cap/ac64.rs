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

//! HCCPARAMS1.AC64: whether the controller drives 64-bit addresses.

use crate::constants::HCCPARAMS1;
use crate::regs::mmio_read32;
pub fn ac64(mmio_base: u64) -> bool {
    // SAFETY: `mmio_base` starts the mapped window, and the capability registers are its first 32
    // bytes.
    (unsafe { mmio_read32(mmio_base + HCCPARAMS1) } & 0x1) != 0
}
