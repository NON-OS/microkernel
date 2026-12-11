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

//! The descriptor of a CPU at work: made for an APIC id, its state read and
//! moved, its bring-up stage recorded and its counters kept.

use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};

use super::cpu_stage::Stage;
use super::types::{CpuDescriptor, CpuState};

impl CpuDescriptor {
    pub const fn new() -> Self {
        Self {
            cpu_id: AtomicU32::new(0),
            apic_id: AtomicU32::new(0),
            state: AtomicU32::new(CpuState::Offline as u32),
            numa_node: 0,
            stack_base: AtomicU64::new(0),
            stack_size: AtomicUsize::new(0),
            idle_cycles: AtomicU64::new(0),
            total_cycles: AtomicU64::new(0),
            current_pid: AtomicU32::new(0),
            idle: AtomicBool::new(false),
            stage: AtomicU32::new(Stage::Unstarted as u32),
            in_service_seen: AtomicU32::new(0),
            preempt_disable_count: AtomicU32::new(0),
            in_interrupt: AtomicBool::new(false),
            last_error: AtomicU32::new(0),
            boot_claim: super::boot_claim::BootClaim::new(),
        }
    }

    pub fn state(&self) -> CpuState {
        CpuState::from(self.state.load(Ordering::Acquire) as u8)
    }

    pub fn set_state(&self, state: CpuState) {
        self.state.store(state as u32, Ordering::Release);
    }

    /// Record where this CPU is. Only its owner writes it; any CPU may read.
    pub fn set_stage(&self, stage: Stage) {
        self.stage.store(stage as u32, Ordering::Release);
    }

    pub fn stage(&self) -> Stage {
        Stage::from_u32(self.stage.load(Ordering::Acquire))
    }

    pub fn is_online(&self) -> bool {
        self.state() == CpuState::Online
    }

    /// Get CPU ID
    pub fn get_cpu_id(&self) -> u32 {
        self.cpu_id.load(Ordering::Acquire)
    }

    /// Get APIC ID
    pub fn get_apic_id(&self) -> u32 {
        self.apic_id.load(Ordering::Acquire)
    }

    /// Identity is published together, before the AP is released, so a reader
    /// that sees one sees both.
    pub fn set_identity(&self, cpu_id: u32, apic_id: u32, stack_size: usize) {
        self.stack_size.store(stack_size, Ordering::Relaxed);
        self.cpu_id.store(cpu_id, Ordering::Relaxed);
        self.apic_id.store(apic_id, Ordering::Release);
    }
}
