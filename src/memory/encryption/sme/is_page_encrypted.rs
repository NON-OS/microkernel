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

//! `is_page_encrypted`: whether a physical address carries the SME C-bit.

use crate::memory::addr::PhysAddr;

pub fn is_page_encrypted(phys_addr: PhysAddr, c_bit_mask: u64) -> bool {
    (phys_addr.as_u64() & c_bit_mask) != 0
}
