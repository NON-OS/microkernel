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

//! Whose a mapping record is (NKA-2026-002, NKA-2026-078). The records were
//! one map for the whole machine keyed by virtual address alone, and every
//! process maps the same addresses: a record one process made was replaced
//! by the next process at that address, MkMunmap in one process deleted
//! those of another, and none was removed when its address space went. Each record
//! is now keyed by the root of the tables it was made in, read from this CPU
//! as the installer reads it, so the pages of a thread are those of its process; a
//! kernel-half page, which every address space shares, is keyed by root 0.

use crate::memory::layout;

/// The root a kernel-half record is kept under.
pub(in crate::memory::paging::manager) const KERNEL_ROOT: u64 = 0;

/// The key of the record for the page at `page_addr`, made or looked up in
/// the tables running on this CPU.
pub(in crate::memory::paging::manager) fn record_key(page_addr: u64) -> (u64, u64) {
    if !layout::in_user_space(page_addr) {
        return (KERNEL_ROOT, page_addr);
    }
    (crate::arch::paging::root_for(page_addr) & !0xFFF, page_addr)
}
