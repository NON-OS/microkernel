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

//! Getters for the detected CPU state: vendor, `cpu_id`, features, cache,
//! topology, per-CPU records and the current APIC id, each an empty value
//! before `init` runs.

use super::cache::CacheInfo;
use super::features::{has_feature as check_feature, CpuFeatures};
use super::identification::CpuId;
use super::per_cpu::PerCpuData;
use super::state_globals::*;
use super::topology::CpuTopology;
use super::vendor::CpuVendor;

/// Before `init` has run, each of these is the empty value of the type.
pub fn vendor() -> CpuVendor {
    cpu_id().vendor
}

pub fn cpu_id() -> CpuId {
    CPU_ID.get().copied().unwrap_or(CpuId::new())
}

pub fn features() -> CpuFeatures {
    CPU_FEATURES.get().copied().unwrap_or(CpuFeatures::new())
}

pub fn cache_info() -> CacheInfo {
    CACHE_INFO.get().copied().unwrap_or_default()
}

pub fn topology() -> CpuTopology {
    TOPOLOGY.get().copied().unwrap_or_default()
}

/// CPU `cpu_id` record, once that CPU has published it.
pub fn per_cpu_data(cpu_id: u16) -> Option<PerCpuData> {
    if cpu_id == 0 {
        BSP_DATA.get().copied()
    } else {
        AP_DATA.get(cpu_id as usize)?.get().copied()
    }
}

#[inline]
pub fn current_cpu_id() -> u16 {
    (super::cpuid_core::cpuid(1).1 >> 24) as u16
}

pub fn has_feature(name: &str) -> bool {
    check_feature(&features(), name)
}
