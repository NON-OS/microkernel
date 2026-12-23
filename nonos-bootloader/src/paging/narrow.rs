// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Permissions of single pages inside a run of large ones. The host proofs
//! run this file over tables in their own memory.

use super::constants::{
    ADDR_MASK_4K, PAGE_SIZE, PAGE_TABLE_ENTRIES, PTE_NX, PTE_P, PTE_PS, PTE_RW,
};
use super::table::PageTable;

/// What a page gives up, or gets back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Narrow {
    /// Reads only.
    ReadOnly,
    /// May run: the loader itself, across the CR3 write.
    Runs,
}

impl Narrow {
    fn of(self, entry: u64) -> u64 {
        match self {
            Self::ReadOnly => entry & !PTE_RW,
            Self::Runs => entry & !PTE_NX,
        }
    }
}

/// Set `how` on every page that holds a byte of `len` at `virt`, splitting the
/// large pages around them, which keep what they had. `frame` gives a zeroed
/// table frame. An address with no mapping is an error, and no bytes are none.
///
/// # Safety
/// `root` and every table under it is a frame the loader allocated, identity
/// mapped and writable, not in use by the CPU; `frame` gives such frames.
pub unsafe fn narrow(
    root: PageTable,
    virt: u64,
    len: u64,
    how: Narrow,
    frame: &mut impl FnMut() -> Result<u64, &'static str>,
) -> Result<(), &'static str> {
    if len == 0 {
        return Ok(());
    }
    let mut page = virt & !(PAGE_SIZE - 1);
    let end = virt.checked_add(len).ok_or("narrow: range past the end")?;
    while page < end {
        // SAFETY: the contract of this fn.
        unsafe {
            let (table, index) = page_entry(root, page, frame)?;
            table.write_entry(index, how.of(table.read_entry(index)));
        }
        page += PAGE_SIZE;
    }
    Ok(())
}

/// The 4 KiB entry of `virt`, made where a larger page held it.
unsafe fn page_entry(
    root: PageTable,
    virt: u64,
    frame: &mut impl FnMut() -> Result<u64, &'static str>,
) -> Result<(PageTable, usize), &'static str> {
    let mut table = root;
    for shift in [39u32, 30, 21] {
        let index = (virt >> shift) as usize & (PAGE_TABLE_ENTRIES - 1);
        // SAFETY: the contract of narrow, for `table` and what it links.
        unsafe {
            let entry = table.read_entry(index);
            if entry & PTE_P == 0 {
                return Err("narrow: address not mapped");
            }
            if entry & PTE_PS != 0 {
                let split = PageTable::from_phys(frame()?);
                fill(split, entry, shift);
                table.write_entry(index, split.phys | PTE_P | PTE_RW);
                table = split;
            } else {
                table = PageTable::from_phys(entry & ADDR_MASK_4K);
            }
        }
    }
    Ok((table, (virt >> 12) as usize & (PAGE_TABLE_ENTRIES - 1)))
}

/// `split` maps what the large page `entry` of `1 << shift` bytes mapped, in
/// pages of the next size down, with its flags.
unsafe fn fill(split: PageTable, entry: u64, shift: u32) {
    let next = shift - 9;
    let base = entry & ADDR_MASK_4K & !((1u64 << shift) - 1);
    let flags = entry & !ADDR_MASK_4K & if next == 12 { !PTE_PS } else { !0 };
    for i in 0..PAGE_TABLE_ENTRIES {
        // SAFETY: the contract of narrow: `split` is a fresh frame.
        unsafe { split.write_entry(i, (base + ((i as u64) << next)) | flags) };
    }
}
