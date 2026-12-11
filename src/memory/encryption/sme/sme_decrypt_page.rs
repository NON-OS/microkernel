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

//! `sme_decrypt_page`: clears the SME C-bit from a physical address.

use crate::memory::addr::PhysAddr;

pub fn sme_decrypt_page(phys_addr: PhysAddr, c_bit_mask: u64) -> PhysAddr {
    PhysAddr::new(phys_addr.as_u64() & !c_bit_mask)
}
