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

//! SMEP, SMAP and UMIP, each reported from a read-back rather than from what
//! was asked for: a hypervisor may drop a CR4 write it does not implement.

pub(super) mod baseline;
pub(super) mod pge;

use core::arch::asm;

use super::super::super::constants::{CR4_SMAP, CR4_SMEP, CR4_UMIP};
use super::cpuid::Supported;

#[derive(Clone, Copy)]
pub(super) struct Cr4Live {
    pub smep: bool,
    pub smap: bool,
    pub umip: bool,
}

pub(super) fn enable(have: Supported) -> Cr4Live {
    // MCE and DE on every CPU alike: an AP starts from the reset value and the
    // boot CPU from what firmware left (NKA-2026-153).
    let mut cr4 = baseline::with_baseline(read(), have.de, have.mce);
    if have.smep {
        cr4 |= CR4_SMEP;
    }
    if have.smap {
        cr4 |= CR4_SMAP;
    }
    if have.umip {
        cr4 |= CR4_UMIP;
    }
    write(cr4);
    let live = read();
    let smap = have.smap && live & CR4_SMAP != 0;
    if smap {
        clear_alignment_check();
    }
    Cr4Live {
        smep: have.smep && live & CR4_SMEP != 0,
        smap,
        umip: have.umip && live & CR4_UMIP != 0,
    }
}

pub(super) fn read() -> u64 {
    let cr4: u64;
    // SAFETY: ring 0 may read CR4, and the read changes no state.
    unsafe { asm!("mov {}, cr4", out(reg) cr4, options(nomem, nostack, preserves_flags)) };
    cr4
}

fn write(cr4: u64) {
    // SAFETY: every bit `enable` sets (DE, MCE, SMEP, SMAP, UMIP) is gated on
    // CPUID reporting it, so none is reserved on this part and the write
    // cannot raise #GP; the rest of the register is written back as read.
    // None of them changes a translation: SMEP, SMAP and UMIP only narrow
    // what ring 0 and user mode may do, DE and MCE only how faults report.
    unsafe { asm!("mov cr4, {}", in(reg) cr4, options(nomem, nostack, preserves_flags)) };
}

/// SMAP only faults while EFLAGS.AC is clear, so firmware leaving AC set would
/// hand us a CR4 bit that protects nothing. Valid only once SMAP is live,
/// which is why the caller checks the read-back bit first.
fn clear_alignment_check() {
    // SAFETY: the caller saw CR4.SMAP read back set, so the part implements
    // SMAP and `clac` is defined; it touches no memory and only clears AC.
    unsafe { asm!("clac", options(nomem, nostack)) };
}
