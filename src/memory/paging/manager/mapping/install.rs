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

//! `install_mapping`: walks the live root for an address and writes the
//! leaf, refusing a `fresh` install where a leaf is already present, and
//! returns the TLB flush the write owes.

use super::super::core::PagingManager;
use super::super::pending_flush::PendingFlush;
use super::super::tlb_scope::mutation_asid;
use super::tables::{direct, last_at};
use crate::arch::paging::descriptor;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::constants::*;
use crate::memory::paging::entry_store::store;
use crate::memory::paging::error::{PagingError, PagingResult};

// CR3 holds the PML4 physical address in bits [51:12]; the low 12 bits are
// flags / PCID. Masking them off yields the active page-table frame.
const CR3_FRAME_MASK: u64 = !0xFFF;

impl PagingManager {
    /// Write the leaf for `va`. A `fresh` leaf is refused, AlreadyMapped and
    /// with nothing written, when one is present: two threads backing the
    /// same fixed range each found it empty, and the leaf of the second replaced
    /// the first and orphaned its frame for good (NKA-2026-069).
    pub(in crate::memory::paging::manager) fn install_mapping(
        &self,
        va: VirtAddr,
        pa: PhysAddr,
        flags: u64,
        fresh: bool,
    ) -> PagingResult<PendingFlush> {
        let va_val = va.as_u64();
        // The live per-cpu cr3, not the cached field of the manager.
        let cr3 = PhysAddr::new(crate::arch::paging::root_for(va_val) & CR3_FRAME_MASK);
        /*
         * SAFETY: cr3 is the root this cpu runs for va, and this walker
         * runs under the manager lock its caller holds (map_leaf takes the manager mutably), so the tables it
         * reaches change under no one else; the leaf write lands in the
         * last-level table `last_at` reached, never in the frame of a block.
         */
        let replaced = unsafe {
            let l1 = &mut *last_at(&mut direct(), cr3, va_val, true, PagingError::AlreadyMapped)?;
            let l1_idx = pt_index(va_val);
            let old = l1[l1_idx];
            if fresh && pte_is_present(old) {
                return Err(PagingError::AlreadyMapped);
            }
            store(&mut l1[l1_idx], descriptor::leaf(pa.as_u64(), flags));
            pte_is_present(old)
        };
        /*
         * Paid by the caller once the manager lock is released; nothing
         * remote is owed when the entry was absent (`after_install`).
         */
        let asid = mutation_asid(va, Some(crate::smp::percpu::active_asid()));
        Ok(PendingFlush::after_install(va, asid, replaced))
    }
}
