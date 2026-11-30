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

//! What ID_AA64MMFR0_EL1 says this core's translation hardware can do.
//!
//! TCR_EL1 must not claim more than the core implements: an intermediate
//! physical address size larger than the core's PA range is a programming
//! error, not a wish, and a 16-bit ASID field on a core with 8-bit ASIDs
//! silently loses the top half of every address-space tag.

use core::arch::asm;

/// The largest `IPS` encoding this kernel uses. 4 KiB granule tables address
/// at most 48 bits without FEAT_LPA2, so a core advertising 52-bit physical
/// addresses is still driven at 48.
const IPS_48_BIT: u64 = 0b101;

fn read_aa64mmfr0() -> u64 {
    let value: u64;
    // SAFETY: ID_AA64MMFR0_EL1 is a read-only identification register that is
    // always readable at EL1. The read has no side effects.
    unsafe {
        asm!("mrs {}, id_aa64mmfr0_el1", out(reg) value, options(nomem, nostack, preserves_flags));
    }
    value
}

/// `IPS` for TCR_EL1, taken from `PARange` and capped at 48 bits.
pub(super) fn intermediate_pa_size() -> u64 {
    let parange = read_aa64mmfr0() & 0xF;
    parange.min(IPS_48_BIT)
}

/// True when the core implements 16-bit ASIDs, which is what `AS` selects.
pub(in crate::arch::aarch64::mmu) fn has_16_bit_asid() -> bool {
    (read_aa64mmfr0() >> 4) & 0xF == 0b0010
}

/// Which translation granules the core implements, from ID_AA64MMFR0_EL1.
/// The kernel's tables use 4 KiB only; 16 KiB matters to Apple's DART, whose
/// pages are 16 KiB whatever granule the CPU walks with.
#[derive(Clone, Copy)]
pub struct Granules {
    pub g4k: bool,
    pub g16k: bool,
    pub g64k: bool,
    pub mmfr0: u64,
}

/// Read the three granule fields. TGran4 (31:28) and TGran64 (27:24) are
/// signed: 0b1111 says absent and any other value present. TGran16 (23:20)
/// is not: 0b0000 says absent, 0b0001 and 0b0010 present (DDI 0487).
pub fn granules() -> Granules {
    let mmfr0 = read_aa64mmfr0();
    Granules {
        g4k: (mmfr0 >> 28) & 0xF != 0xF,
        g16k: (mmfr0 >> 20) & 0xF != 0,
        g64k: (mmfr0 >> 24) & 0xF != 0xF,
        mmfr0,
    }
}
