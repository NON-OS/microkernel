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

//! The CPU identity, features, caches and topology, and each CPU
//! record, each written once and read after: a spin::Once publishes the value
//! with release and acquire, so no reader sees one half written and no
//! `static mut` is read while another CPU writes it.

use super::cache::CacheInfo;
use super::features::CpuFeatures;
use super::identification::CpuId;
use super::per_cpu::{PerCpuData, MAX_CPUS};
use super::topology::CpuTopology;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use spin::Once;

pub static BSP_DATA: Once<PerCpuData> = Once::new();
pub static AP_DATA: [Once<PerCpuData>; MAX_CPUS] = {
    const INIT: Once<PerCpuData> = Once::new();
    [INIT; MAX_CPUS]
};
pub static CPU_ID: Once<CpuId> = Once::new();
pub static CPU_FEATURES: Once<CpuFeatures> = Once::new();
pub static CACHE_INFO: Once<CacheInfo> = Once::new();
pub static TOPOLOGY: Once<CpuTopology> = Once::new();
pub static INITIALIZED: AtomicBool = AtomicBool::new(false);
pub static CPU_COUNT: AtomicU32 = AtomicU32::new(0);

#[inline]
pub fn is_initialized() -> bool {
    INITIALIZED.load(Ordering::Acquire)
}

#[inline]
pub fn cpu_count() -> u32 {
    CPU_COUNT.load(Ordering::Acquire)
}
