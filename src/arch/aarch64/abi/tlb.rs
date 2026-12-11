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

//! Single-page TLB flush for `ArchOps`: TLBI VAAE1IS on the page, all ASIDs,
//! inner shareable, between DSBs and followed by an ISB.

use core::arch::asm;

use crate::memory::addr::VirtAddr;

#[inline(always)]
pub(super) unsafe fn flush_one(addr: VirtAddr) {
    let page = crate::arch::aarch64::mmu::tlbi_operand::vaae1is(addr.as_u64());
    asm!(
        "dsb ishst",
        "tlbi vaae1is, {0}",
        "dsb ish",
        "isb",
        in(reg) page,
        options(nostack),
    );
}
