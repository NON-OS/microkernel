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

//! `unmap_page`: remove one page from the kernel tables, splitting a large
//! leaf where needed.

use super::branch::{child, split_leaf};
use super::mode::TOP_LEVEL;
use super::state::root_table;
use super::sv48::Sv48;
use super::table::PageTable;
use super::tlb;

/// # Safety
/// No code still uses `virt`: the page is the caller to take away.
pub unsafe fn unmap_page(virt: u64) {
    let va = virt as usize;
    // SAFETY: the contract of this fn; the TLB entry is dropped after the write.
    unsafe {
        if unmap_from(root_table(), va, TOP_LEVEL) {
            tlb::flush_tlb_page(va);
        }
    }
}

unsafe fn unmap_from(table: &mut PageTable, va: usize, level: usize) -> bool {
    let index = Sv48::vpn(va, level);
    if !table.is_valid(index) {
        return false;
    }
    if table.is_leaf(index) {
        return unmap_leaf(table, index, va, level);
    }
    match child(table, index) {
        Some(next) => unmap_from(next, va, level - 1),
        None => false,
    }
}

unsafe fn unmap_leaf(table: &mut PageTable, index: usize, va: usize, level: usize) -> bool {
    if level == 0 {
        table.clear_entry(index);
        return true;
    }
    match split_leaf(table, index, level) {
        Some(next) => unmap_from(next, va, level - 1),
        None => false,
    }
}
