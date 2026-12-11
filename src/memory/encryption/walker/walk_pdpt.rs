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

//! `walk_pdpt`: sets the C-bit on each present 1 GiB entry of a PDPT and
//! descends into its page directories, counting changed entries.

use super::set_cbit_on_pte::set_cbit_on_pte;
use super::walk_pd::walk_pd;
use crate::memory::layout::DIRECTMAP_BASE;
use crate::memory::paging::constants::{
    pte_address, pte_is_huge, pte_is_present, PAGE_TABLE_ENTRIES,
};

/// # Safety
/// `pdpt_phys` is the physical address of a live PDPT of the kernel tables,
/// mapped by the directmap, which no other CPU walks or changes while this
/// runs, and `c_bit_mask` is the validated C-bit of this machine.
pub(super) unsafe fn walk_pdpt(pdpt_phys: u64, c_bit_mask: u64) -> u64 {
    let table_va = DIRECTMAP_BASE + (pdpt_phys & !c_bit_mask);
    // SAFETY: the table this address names is live and mapped by the
    // directmap, and nothing else holds it while this walks (the contract
    // of this function), so the one mutable reference is unaliased.
    let table = unsafe { &mut *(table_va as *mut [u64; PAGE_TABLE_ENTRIES]) };
    let mut touched = 0u64;
    for slot in table.iter_mut() {
        let value = *slot;
        if !pte_is_present(value) {
            continue;
        }
        if pte_is_huge(value) {
            if set_cbit_on_pte(slot, c_bit_mask) {
                touched += 1;
            }
            continue;
        }
        let child_phys = pte_address(value);
        // SAFETY: a present, not huge PDPT entry names the next page
        // directory of the same live tables, under the same contract.
        touched += unsafe { walk_pd(child_phys, c_bit_mask) };
    }
    touched
}
