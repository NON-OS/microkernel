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

//! Which CPU is running this code.

use core::sync::atomic::Ordering;

use super::cpu::apic_to_cpu_id;
use super::state::CPU_COUNT;

/// Resolved from the id of the interrupt controller, not from the per-CPU register.
/// A `gs:`-relative read would be one load instead of this scan, but it is only
/// correct while kernel code always runs on the kernel GS base, and two kinds
/// of entry still do not: NMI, which may land between an entry and its swapgs
/// and stays on a plain wrapper (interrupts/idt/table_ist.rs), and the
/// broker driver-line vectors, `x86-interrupt` wrappers with no swapgs
/// (table_irqs.rs). Every exception and the timer, keyboard, mouse and
/// int-0x80 vectors swapgs in their trampolines. Move to the per-CPU register
/// once those two do too (NKA-2026-033).
///
/// The answer is never guessed. Before, this ended in `unwrap_or(0)`, and 0 is
/// the one answer that must never be assumed: the current process is tracked
/// per CPU and every capability check in the syscall layer is keyed on it, so
/// a CPU quietly claiming to be the boot CPU would read and write another
/// CPU current process and be granted its authority.
#[inline]
pub fn cpu_id() -> usize {
    match resolve() {
        Ok(index) => index,
        Err(apic_id) => super::cpu_unregistered::unregistered(apic_id),
    }
}

/// [`cpu_id`] for callers that can do without an answer.
///
/// `None` means this CPU is not in the descriptor table: an AP between its
/// first instruction and its registration. A caller that only offers help to
/// other CPUs, such as a shootdown serve point, skips its work on `None`
/// instead of halting; the CPU cannot be a shootdown target before it is
/// registered, so there is nothing it could owe.
#[inline]
pub(crate) fn try_cpu_id() -> Option<usize> {
    resolve().ok()
}

/// The descriptor index for this CPU (the arch dense one), or its APIC id.
#[inline]
fn resolve() -> Result<usize, u32> {
    // The index this CPU wrote into its own IA32_TSC_AUX when it registered,
    // read without CPUID, which is a VM exit (NKA-2026-164).
    #[cfg(target_arch = "x86_64")]
    if let Some(index) = crate::arch::x86_64::cpu::tsc_aux_index::index() {
        return Ok(index);
    }
    let apic_id = crate::arch::cpu::get_cpu_id();
    if let Some(index) = crate::arch::cpu::dense_cpu_index().or_else(|| apic_to_cpu_id(apic_id)) {
        return Ok(index);
    }
    if CPU_COUNT.load(Ordering::Acquire) == 0 {
        // Nothing is registered yet, so this is the boot CPU before
        // `smp::init_bsp` filled in its descriptor.
        return Ok(0);
    }
    Err(apic_id)
}

/// [`cpu_id`] as the `u32` the interrupt layer takes.
pub fn current_cpu_id() -> u32 {
    cpu_id() as u32
}
