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

//! TPIDR2_EL0 at EL0, which the lazy ZA of the SME ABI save uses: readable at
//! all (the kernel sets SCTLR_EL1.EnTP2 where it offers SME), 0 in a task
//! that never wrote it, and a value written kept across `YIELDS` yields.

use nonos_libc::mk_yield;

const YIELDS: usize = 200;
const MARK: u64 = 0x5450_4944_5232_0001;

fn read() -> u64 {
    let v: u64;
    // SAFETY: an EL0 read of TPIDR2_EL0, which EnTP2 allows; it changes nothing.
    unsafe { core::arch::asm!("mrs {}, S3_3_C13_C0_5", out(reg) v, options(nomem, nostack)) };
    v
}

fn write(v: u64) {
    // SAFETY: an EL0 write of the TPIDR2_EL0 of this task; no memory is touched.
    unsafe { core::arch::asm!("msr S3_3_C13_C0_5, {}", in(reg) v, options(nomem, nostack)) };
}

/// Whether TPIDR2_EL0 starts 0 and keeps what is written across yields.
pub fn kept() -> bool {
    let fresh = read() == 0;
    write(MARK);
    for _ in 0..YIELDS {
        let _ = mk_yield();
    }
    let back = read() == MARK;
    write(0);
    fresh && back
}
