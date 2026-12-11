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

//! The SMP counters: per CPU and across all of them.

extern crate alloc;

use alloc::vec::Vec;

use super::types::CpuState;

#[derive(Debug)]
pub struct SmpStats {
    pub cpu_count: usize,
    pub cpus_online: usize,
    pub bsp_apic_id: u32,
    pub per_cpu: Vec<CpuStats>,
}

#[derive(Debug)]
pub struct CpuStats {
    pub cpu_id: u32,
    pub apic_id: u32,
    pub state: CpuState,
    pub idle_cycles: u64,
    pub total_cycles: u64,
    pub current_pid: u32,
}

impl CpuStats {
    /// Get CPU ID
    pub fn cpu_id(&self) -> u32 {
        self.cpu_id
    }

    /// Get APIC ID
    pub fn apic_id(&self) -> u32 {
        self.apic_id
    }

    /// Get CPU state
    pub fn state(&self) -> CpuState {
        self.state
    }

    /// Get idle cycles
    pub fn idle_cycles(&self) -> u64 {
        self.idle_cycles
    }

    /// Get total cycles
    pub fn total_cycles(&self) -> u64 {
        self.total_cycles
    }

    /// Get current PID
    pub fn current_pid(&self) -> u32 {
        self.current_pid
    }
}

impl SmpStats {
    /// Get CPU count
    pub fn cpu_count(&self) -> usize {
        self.cpu_count
    }

    /// Get online CPU count
    pub fn cpus_online(&self) -> usize {
        self.cpus_online
    }

    /// Get BSP APIC ID
    pub fn bsp_apic_id(&self) -> u32 {
        self.bsp_apic_id
    }
}
