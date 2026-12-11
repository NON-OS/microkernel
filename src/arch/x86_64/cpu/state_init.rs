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

//! CPU detection init: `init` detects the boot CPU once and publishes its
//! record; `init_ap` loads an AP GDT and TSS before publishing its record.

use super::cache::CacheInfo;
use super::error::CpuError;
use super::features::CpuFeatures;
use super::frequency::{core_frequency, tsc_frequency};
use super::identification::CpuId;
use super::per_cpu::{PerCpuData, MAX_CPUS};
use super::state_globals::*;
use super::topology::CpuTopology;
use core::sync::atomic::Ordering;

pub fn init() -> Result<(), CpuError> {
    if INITIALIZED.swap(true, Ordering::SeqCst) {
        return Err(CpuError::AlreadyInitialized);
    }
    let id = *CPU_ID.call_once(CpuId::detect);
    let features = *CPU_FEATURES.call_once(CpuFeatures::detect);
    let cache = *CACHE_INFO.call_once(CacheInfo::detect);
    TOPOLOGY.call_once(CpuTopology::detect);
    let mut bsp = PerCpuData::new();
    bsp.cpu_id = 0;
    bsp.apic_id = id.apic_id as u32;
    bsp.tsc_frequency = tsc_frequency();
    bsp.core_frequency = core_frequency();
    bsp.features = features;
    bsp.cache = cache;
    bsp.initialized = true;
    BSP_DATA.call_once(|| bsp);
    CPU_COUNT.store(1, Ordering::Release);
    Ok(())
}

// Load this AP GDT/TSS before publishing AP_DATA; an exception
// taken with a stale TSS targets the ISTs of the BSP.
/// # Safety
/// On AP `cpu_id` itself, once, with interrupts off, at its bring-up.
pub unsafe fn init_ap(cpu_id: u16, apic_id: u32) -> Result<(), CpuError> {
    if cpu_id == 0 || (cpu_id as usize) >= MAX_CPUS {
        return Err(CpuError::InvalidCpuId);
    }
    // SAFETY: the contract of gdt::init_ap is that of this fn: on AP `cpu_id`, once.
    unsafe {
        super::super::gdt::init_ap(cpu_id as u32).map_err(|_| CpuError::InvalidCpuId)?;
    }
    let mut data = PerCpuData::new();
    data.cpu_id = cpu_id;
    data.apic_id = apic_id;
    data.tsc_frequency = tsc_frequency();
    data.core_frequency = core_frequency();
    data.features = CpuFeatures::detect();
    data.cache = CacheInfo::detect();
    data.initialized = true;
    // Published whole: a reader on another CPU sees all of it or none.
    AP_DATA[cpu_id as usize].call_once(|| data);
    CPU_COUNT.fetch_add(1, Ordering::Release);
    Ok(())
}
