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

//! What EL0 may not reach on this CPU whatever its reset left: the debug
//! channel and the performance counters.

use core::arch::asm;

/// MDSCR_EL1.TDCC: EL0 accesses to the debug channel trap. The rest of the
/// register is clear, so no breakpoint, watchpoint or single step is on.
const MDSCR_TDCC: u64 = 1 << 12;

/// Both registers come out of reset with fields the architecture leaves
/// UNKNOWN (DDI 0487, MDSCR_EL1 and PMUSERENR_EL0), so they are written whole,
/// on every CPU, and once more when a CPU wakes from a powerdown.
pub fn close_to_el0() {
    let dfr0: u64;
    // SAFETY: EL1 writes its own MDSCR_EL1 and reads an ID register; the write
    // only takes debug access away. Its ISB makes it hold before EL0 runs.
    unsafe {
        asm!(
            "msr mdscr_el1, {}", "isb", "mrs {}, id_aa64dfr0_el1",
            in(reg) MDSCR_TDCC, out(reg) dfr0, options(nostack)
        );
    }
    if has_pmu(dfr0) {
        // SAFETY: the CPU has a PMUv3, whose PMUSERENR_EL0 EL1 may write; zero
        // traps every EL0 access to a counter.
        unsafe { asm!("msr pmuserenr_el0, xzr", "isb", options(nostack)) };
    }
}

/// ID_AA64DFR0_EL1.PMUVer, 11:8: 0 is no PMU, 0xf one that is not PMUv3.
pub(super) const fn has_pmu(dfr0: u64) -> bool {
    !matches!(dfr0 >> 8 & 0xf, 0 | 0xf)
}
