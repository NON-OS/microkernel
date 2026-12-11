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

//! `idle_cpu`: wait for an interrupt with interrupts opened for the wait.
//! x86_64 spins instead when the LAPIC timer may not survive a halt, and
//! returns with interrupts closed; aarch64 and riscv64 return them open.

use core::arch::asm;

// idle_cpu: enable interrupts atomically with the halt. When the platform
// cannot guarantee the LAPIC timer survives a halt (no ARAT and C1E not
// disabled), spin with interrupts enabled instead so the scheduler tick
// keeps arriving. The spin still lets any pending interrupt fire (sti) and
// `pause` keeps it cheap; the next scheduler pass re-checks the runqueue.
/// Wait for an interrupt. Returns with interrupts CLOSED on x86_64, whatever
/// they were going in. aarch64 and riscv64 return them open: a caller shared
/// between arches must set the state it needs itself, not assume either.
#[cfg(target_arch = "x86_64")]
#[inline(always)]
pub fn idle_cpu() {
    use crate::arch::x86_64::interrupt::{cli, sti};
    if crate::arch::x86_64::interrupt::apic::idle_timer::halt_safe() {
        // SAFETY: The shadow of STI keeps a pending wake inside the HLT. Not
        // `nomem`: the scheduler state read around it must not move across.
        unsafe {
            asm!("sti; hlt", options(nostack));
        }
    } else {
        sti();
        for _ in 0..4096 {
            core::hint::spin_loop();
        }
    }
    // Callers loop over scheduler state (run queue, process table) right
    // after idling and rely on the kernel-wide IF=0 discipline for those
    // locks; returning with interrupts still enabled lets the timer ISR
    // land inside the next lock section of the caller and spin-deadlock the core.
    cli();
}

/// The wait `arch::idle` makes, masked going in. Returns with IRQs OPEN on
/// aarch64, whatever they were going in; x86_64 returns them closed. A caller
/// shared between arches must set the state it needs itself, not assume either.
#[cfg(target_arch = "aarch64")]
#[inline(always)]
pub fn idle_cpu() {
    // IRQ and FIQ, which on aarch64 move together.
    // SAFETY: masking IRQ and FIQ only stops this CPU taking them; wait()
    // opens them itself around the instruction that waits.
    unsafe {
        asm!("msr daifset, #3", options(nostack));
    }
    crate::arch::aarch64::idle_states::wait();
    // SAFETY: unmasking IRQ and FIQ, as on entry to the idle call; their
    // handlers are installed. No `nomem`: accesses must not move across.
    unsafe {
        asm!("msr daifclr, #3", options(nostack));
    }
}

/// Wait for an interrupt. Returns with interrupts OPEN on riscv64 (SIE set),
/// as on aarch64; x86_64 returns them closed. A caller shared between arches
/// must set the state it needs itself, not assume either.
#[cfg(target_arch = "riscv64")]
#[inline(always)]
pub fn idle_cpu() {
    // SAFETY: setting sstatus.SIE lets this hart take interrupts, whose trap
    // vector is installed, and WFI waits for one. Not `nomem`: memory
    // accesses must not move across the unmask.
    unsafe {
        asm!("csrsi sstatus, 2", "wfi", options(nostack));
    }
}
