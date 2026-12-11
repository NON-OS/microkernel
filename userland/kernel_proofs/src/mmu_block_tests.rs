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
//! The page mapper of the MMU (memory/mmu, map_kernel_memory) followed any
//! present entry as a table, as the paging manager walkers once did: a
//! 1 GiB or 2 MiB block at level 3 or 2 had its data frame read as a table
//! and a leaf written into it. Both levels now refuse a block first.

const PAGE: &str = include_str!("../../../src/memory/mmu/mmu/mapping/page.rs");

#[test]
fn both_block_levels_are_refused_before_they_are_followed() {
    let b: String = PAGE.split_whitespace().collect();
    for (entry, next) in [("pdpt_entry_ptr", "pd_virt"), ("pd_entry_ptr", "pt_virt")] {
        let check = format!("}}elseif*{entry}&PTE_HUGE_PAGE!=0{{returnErr(MmuError::BlockMapped);");
        let at = b.find(&check).unwrap_or_else(|| panic!("{entry}: no block check"));
        let follow = format!("PhysAddr::new(pte_address(*{entry}))");
        let used = b.find(&format!("let{next}=")).expect("the next level");
        assert!(at < b.find(&follow).unwrap() && b.find(&follow).unwrap() < used, "{entry}");
    }
}
