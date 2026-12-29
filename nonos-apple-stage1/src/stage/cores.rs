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

//! The other cores: the table they read their MPIDR from, starting each
//! through its implementation registers and waiting for it to check in, and
//! how deep the stack of the booting core has reached.

use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};

use crate::machine::Machine;
use crate::start::{self, Write};
use crate::{CORES, STACK, STAGE1_CHECKIN, STAGE1_MPIDRS, STAGE1_STACKS};

/// MPIDR_EL1 Aff3, Aff2, Aff1 and Aff0.
const AFFINITY: u64 = 0xff_00ff_ffff;
/// Cores started, and cores that checked in.
#[no_mangle]
static mut STAGE1_STARTED: u64 = 0;

fn dsb() {
    // SAFETY: a barrier; no memory or register is changed.
    unsafe { core::arch::asm!("dsb sy", "sev", options(nostack, preserves_flags)) };
}

pub(super) fn counter() -> (u64, u64) {
    let (now, freq): (u64, u64);
    // SAFETY: reading the generic counter and its frequency has no effect.
    unsafe {
        core::arch::asm!("isb", "mrs {}, cntpct_el0", out(reg) now, options(nostack, preserves_flags));
        core::arch::asm!("mrs {}, cntfrq_el0", out(reg) freq, options(nostack, preserves_flags));
    }
    (now, freq)
}

/// How deep the stack of the booting core has reached: it starts zeroed with
/// the rest of `.bss` and grows down, so the lowest byte not zero marks the
/// deepest point. A frame that wrote only zeros there would hide, so this
/// is a floor, not an exact figure.
pub(super) fn stack_used() -> usize {
    // SAFETY: reading the stack of the booting core, below where it runs.
    let stack = unsafe { &*addr_of!(STAGE1_STACKS[0]) };
    STACK - stack.iter().position(|b| *b != 0).unwrap_or(STACK)
}

/// Fill the core table, start every other core and wait up to 100 ms for
/// each to check in, as m1n1 waits. A core finds itself by Aff1:Aff0 alone,
/// since the M5 performance cores read 0x0101xx where the tree gives 0x1xx.
pub(super) fn start_cores(m: &mut Machine, base: u64) -> (u64, u64) {
    let cpus = m.cpus[..m.cpu_count].iter().flatten();
    let low = |c: &crate::machine::Cpu| c.mpidr & 0xffff;
    let twice = |c: &crate::machine::Cpu| cpus.clone().filter(|o| low(o) == low(c)).count() > 1;
    for (i, cpu) in cpus.clone().enumerate().take(CORES) {
        // Two cores alike in Aff1:Aff0 could take the slot of the other: neither is listed.
        let entry = if twice(cpu) { u64::MAX } else { low(cpu) };
        // SAFETY: no secondary runs yet; the table is read only by them.
        unsafe { write_volatile(addr_of_mut!(STAGE1_MPIDRS[i]), entry) };
    }
    dsb();
    let (mut started, mut up) = (0u64, 0u64);
    for (i, cpu) in cpus.enumerate().take(CORES).filter(|(_, c)| !c.boot) {
        // SAFETY: the tree names the implementation registers of the core.
        let rvbar = unsafe { read_volatile(cpu.impl_reg as *const u64) };
        let Ok(writes) = start::writes(m, cpu, base, rvbar) else { continue };
        for w in writes.into_iter().flatten() {
            // SAFETY: `start::writes` named these registers, from the tree,
            // for this core; the MMU is off, so they are device accesses.
            unsafe {
                match w {
                    Write::U64 { at, value } => write_volatile(at as *mut u64, value),
                    Write::U32 { at, value } => write_volatile(at as *mut u32, value),
                }
            }
        }
        started += 1;
        let (begin, freq) = counter();
        loop {
            // SAFETY: the core writes its check-in once, with a dsb.
            if unsafe { read_volatile(addr_of!(STAGE1_CHECKIN[i])) } != 0 {
                up += 1;
                break;
            }
            let (now, _) = counter();
            if now.wrapping_sub(begin) > freq / 10 {
                break;
            }
            core::hint::spin_loop();
        }
    }
    // SAFETY: only the booting core writes it.
    unsafe { write_volatile(addr_of_mut!(STAGE1_STARTED), started << 32 | up) };
    // The kernel tree names each core by its own MPIDR_EL1, not the tree
    // value (0x0101xx for 0x1xx on the M5): checked-in cores wrote theirs.
    for (i, cpu) in m.cpus[..m.cpu_count].iter_mut().flatten().enumerate().take(CORES) {
        // SAFETY: a secondary that checked in wrote its slot before sev.
        let seen = unsafe { read_volatile(addr_of!(STAGE1_CHECKIN[i])) };
        let seen = if cpu.boot { boot_mpidr() } else { seen };
        if seen != 0 {
            cpu.mpidr = seen & AFFINITY;
        }
    }
    (started, up)
}

/// MPIDR_EL1 of the booting core, which the kernel entry takes as the boot CPU.
pub fn boot_mpidr() -> u64 {
    let v: u64;
    // SAFETY: reading MPIDR_EL1 at EL2 has no effect.
    unsafe {
        core::arch::asm!("mrs {}, mpidr_el1", out(reg) v, options(nomem, nostack, preserves_flags))
    };
    v
}
