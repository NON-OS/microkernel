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

//! `CpuState` and `CpuDescriptor`: what the kernel keeps per CPU.

extern crate alloc;

use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum CpuState {
    Offline = 0,
    Starting = 1,
    Online = 2,
    GoingOffline = 3,
    Halted = 4,
}

impl CpuState {
    /// Never runs kernel code again, so no TLB entry of it matters. `Offline`:
    /// never started, given up on before it claimed its start
    /// (`ap_unit::abandon`), or parked at a checkpoint and then reset
    /// (`ap_unit::park`), held by INIT, which emptied its TLB. `Halted`: stopped
    /// for good by a power-off or a panic.
    pub(crate) const fn never_answers(self) -> bool {
        matches!(self, CpuState::Offline | CpuState::Halted)
    }
}

impl From<u8> for CpuState {
    fn from(v: u8) -> Self {
        match v {
            0 => CpuState::Offline,
            1 => CpuState::Starting,
            2 => CpuState::Online,
            3 => CpuState::GoingOffline,
            4 => CpuState::Halted,
            _ => CpuState::Offline,
        }
    }
}

#[repr(C, align(64))]
pub struct CpuDescriptor {
    /// Written once by the BSP before the AP is started, read afterwards by
    /// that AP and by any CPU sending it an IPI. Atomic because the
    /// descriptors live in a shared static: a plain field written through a
    /// cast from `&self` is a data race the compiler may reorder or drop.
    pub cpu_id: AtomicU32,
    pub apic_id: AtomicU32,
    pub(super) state: AtomicU32,
    pub numa_node: u32,
    pub stack_base: AtomicU64,
    pub stack_size: AtomicUsize,
    pub idle_cycles: AtomicU64,
    pub total_cycles: AtomicU64,
    pub current_pid: AtomicU32,
    /// Set by the idle loop of this CPU while it is halted with nothing to run.
    /// Read by `wake_idle_cpu` to pick a CPU worth interrupting. Only ever
    /// written by its owner, so a stale read costs a redundant IPI or one
    /// timer tick of latency, never a lost task: the idle loop rechecks the
    /// run queue after every wake.
    pub idle: AtomicBool,
    pub preempt_disable_count: AtomicU32,
    pub in_interrupt: AtomicBool,
    pub last_error: AtomicU32,
    /// Where this CPU last was, as a `Stage`. Written as it passes each point
    /// on the bring-up and idle path, never cleared, so a CPU that has stopped
    /// answering can be placed by another CPU reading it.
    ///
    /// From outside, a halted CPU and a CPU spinning with interrupts masked
    /// are the same silence, and which one it is decides which subsystem is at
    /// fault. Without this the only evidence was a shootdown timing out two
    /// subsystems away from wherever the CPU actually stopped.
    pub stage: AtomicU32,
    /// Lowest vector this CPU had in service when it last looked. Zero means
    /// it has not looked yet, one means it looked and found nothing, and any
    /// larger value is the vector plus two.
    ///
    /// Three values, not two, because the first version of this field used
    /// zero for both "never recorded" and "nothing in service" and the
    /// resulting `isr=none` in a dump said neither. A field that cannot
    /// distinguish "no" from "no answer" is the same defect as a field
    /// nothing writes.
    ///
    /// Recorded by the CPU itself: the registers of the local APIC are per-CPU
    /// behind one address, so no other CPU can read those of this one. Stored rather
    /// than printed, so a CPU wedged on the serial lock still reports it.
    pub in_service_seen: AtomicU32,
    /// The first act of the AP and the boot CPU give-up race for this; see
    /// `boot_claim`. Whoever wins decides whether the AP runs.
    pub boot_claim: super::boot_claim::BootClaim,
}
