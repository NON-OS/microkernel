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

//! Address space switch for `ArchOps`: loads a translation root with its
//! own ASID through `mmu::asid::switch_root`.

use crate::memory::addr::PhysAddr;

/// With the ASID of the root: written bare, every root ran as ASID 0 and a
/// switch flushed nothing, so one process could hit the entries of another.
#[inline(always)]
pub(super) unsafe fn switch(root: PhysAddr) {
    // SAFETY: `root` per the contract of this fn, the same as those of switch_root.
    unsafe { crate::arch::aarch64::mmu::asid::switch_root(root.as_u64()) }
}
