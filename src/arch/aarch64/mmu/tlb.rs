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

//! Inner shareable TLB maintenance: TLBI VMALLE1IS for everything, VAAE1IS
//! for one page in every ASID, ASIDE1IS for one ASID. VAAE1 is the one that
//! stays on this CPU.

use core::arch::asm;

use super::tlbi_operand;

pub fn flush_tlb_all() {
    // SAFETY: TLB maintenance only drops cached translations, so the next access walks the tables
    // again; the DSBs and ISB order it.
    unsafe {
        asm!("dsb ishst", "tlbi vmalle1is", "dsb ish", "isb", options(nostack));
    }
}

pub fn flush_tlb_page(addr: u64) {
    let page = tlbi_operand::vaae1is(addr);
    // SAFETY: TLB maintenance only drops cached translations, so the next access walks the tables
    // again; the DSBs and ISB order it.
    unsafe {
        asm!("dsb ishst", "tlbi vaae1is, {0}", "dsb ish", "isb", in(reg) page, options(nostack));
    }
}

/// Drop one page, in every ASID, from the TLB of this CPU alone. The first
/// DSB still shows the new entry to the walker of every CPU.
pub fn flush_tlb_page_here(addr: u64) {
    // The operand of VAAE1 is laid out as that of VAAE1IS.
    let page = tlbi_operand::vaae1is(addr);
    // SAFETY: TLB maintenance only drops cached translations, so the next access walks the tables
    // again; the DSBs and ISB order it.
    unsafe {
        asm!("dsb ishst", "tlbi vaae1, {0}", "dsb nsh", "isb", in(reg) page, options(nostack));
    }
}

pub fn flush_tlb_asid(asid: u16) {
    let asid_val = (asid as u64) << 48;
    // SAFETY: TLB maintenance only drops cached translations, so the next access walks the tables
    // again; the DSBs and ISB order it.
    unsafe {
        asm!("dsb ishst", "tlbi aside1is, {0}", "dsb ish", "isb", in(reg) asid_val, options(nostack));
    }
}
