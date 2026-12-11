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

//! `count_pml4_entries`: counts the nonzero entries in a slice of a root
//! page table, read through the directmap.

/// Present-looking entries of the root at `pml4_phys` within `range`.
///
/// # Safety
/// `pml4_phys` is a page-table root (the one this cpu runs), so its frame
/// holds 512 entries; `range` lies within 0..512.
pub(super) unsafe fn count_pml4_entries(
    pml4_phys: u64,
    range: core::ops::Range<usize>,
) -> Option<usize> {
    let virt = crate::memory::unified::phys_to_virt(crate::memory::addr::PhysAddr::new(pml4_phys))?;
    // SAFETY: the frame of the root through the directmap (phys_to_virt checked
    // it lies there), 512 entries by the contract, only read.
    let table = unsafe { &*(virt.as_u64() as *const [u64; 512]) };
    Some(table[range].iter().filter(|&&entry| entry != 0).count())
}
