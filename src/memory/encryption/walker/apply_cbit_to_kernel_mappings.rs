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

//! `apply_cbit_to_kernel_mappings`: validates the C-bit position, sets it
//! on every kernel mapping under PML4 entries 256 and 511, reloads CR3 and
//! returns how many entries changed.

use super::reload_cr3::reload_cr3;
use super::walk_pml4_entry::walk_pml4_entry;
use crate::memory::encryption::cbit_validate::validate_c_bit_position;
use crate::memory::encryption::error::MemEncryptionResult;
use crate::memory::paging::tlb::get_cr3;

/// # Safety
/// Ring 0, on the boot CPU before any other CPU runs, with the tables CR3
/// names live and mapped by the directmap; every kernel mapping under PML4
/// entries 256 and 511 must name memory that is to be read encrypted.
pub unsafe fn apply_cbit_to_kernel_mappings(c_bit_position: u8) -> MemEncryptionResult<u64> {
    validate_c_bit_position(c_bit_position)?;
    let c_bit_mask = 1u64 << c_bit_position;
    let cr3 = get_cr3().as_u64();
    let mut touched = 0u64;
    // SAFETY: CR3 names the live PML4, which no other CPU walks yet (the
    // contract of this function), and the mask is the validated C-bit.
    touched += unsafe { walk_pml4_entry(cr3, 256, c_bit_mask) };
    // SAFETY: as above, for the kernel image half.
    touched += unsafe { walk_pml4_entry(cr3, 511, c_bit_mask) };
    reload_cr3();
    Ok(touched)
}
