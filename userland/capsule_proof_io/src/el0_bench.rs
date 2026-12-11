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

//! The costs an EL0 task sees, timed on the generic counter EL0 may read:
//! a system call round trip (MkGetPid, which does nothing but answer) and
//! a yield (MkYield: the trap, the scheduler pick and the switch back).
//! Under QEMU these are the figures of the emulator, a baseline for the M5.

use core::arch::asm;

use nonos_libc::{mk_getpid, mk_yield, slice::bytes::debug_line};

const N: u64 = 2000;

fn counter() -> u64 {
    let v: u64;
    // SAFETY: CNTVCT_EL0 is readable at EL0 (the kernel sets CNTKCTL_EL1,
    // timer/control.rs); the ISB keeps the read after the code before it.
    unsafe { asm!("isb", "mrs {}, cntvct_el0", out(reg) v, options(nomem, nostack)) };
    v
}

fn frequency() -> u64 {
    let v: u64;
    // SAFETY: CNTFRQ_EL0 is readable at every exception level.
    unsafe { asm!("mrs {}, cntfrq_el0", out(reg) v, options(nomem, nostack)) };
    v
}

/// Nanoseconds per call of `f`, over N calls.
fn per_call(f: impl Fn()) -> u64 {
    let start = counter();
    for _ in 0..N {
        f();
    }
    let ticks = counter().wrapping_sub(start);
    (ticks * 1_000_000_000 / frequency().max(1)) / N
}

pub fn run() {
    let getpid = per_call(|| {
        let _ = mk_getpid();
    });
    let yielded = per_call(|| {
        let _ = mk_yield();
    });
    let line = alloc::format!(
        "[BENCH-EL0] syscall {getpid} ns, yield {yielded} ns, {N} calls each, counter {} Hz\n",
        frequency()
    );
    let _ = debug_line(line.as_bytes());
}
