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

//! The machine as `MkProcStat` reports it, ahead of the entries. Mirrors
//! the kernel procstat_header.rs field for field; appended, never
//! inserted. Load averages are Q11 fixed point: 2048 reads as 1.00.

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ProcStatHeader {
    pub total_ticks: u64,
    pub count: u32,
    pub version: u32,
    pub mem_total_kb: u64,
    /// 1/5/15-minute load averages in Q11 fixed point: 2048 reads as 1.00.
    pub load_avg_fixed: [u64; 3],
    pub idle_ticks: u64,
    pub mem_free_kb: u64,
    pub heap_used_kb: u64,
    pub heap_total_kb: u64,
    pub uptime_ms: u64,
    pub context_switches: u64,
    pub syscalls: u64,
    pub ipc_messages: u64,
    pub interrupts: u64,
    pub faults: u64,
    pub cpus_online: u32,
    /* Installation intent, boot profile, and device isolation flags. */
    pub boot_flags: u32,
    pub user_ticks: u64,
    pub kernel_ticks: u64,
    pub largest_free_kb: u64,
    pub heap_peak_kb: u64,
    pub heap_allocs: u64,
    /*
     * Version 4: the app switches the kernel carries and those first-boot
     * setup turned off, as nonos_policy_proto::apps has the bits.
     */
    pub apps_present: u32,
    pub apps_off: u32,
}

/* The boot menu "Install NONOS" entry started this boot. */
pub const BOOT_INSTALL_REQUESTED: u32 = 1;
/* The boot profile chosen in the menu; Standard sets none. */
pub const BOOT_PROFILE_HARDENED: u32 = 1 << 1;
pub const BOOT_PROFILE_SAFE: u32 = 1 << 2;
pub const BOOT_PROFILE_AIR_GAPPED: u32 = 1 << 3;
pub const BOOT_PROFILE_RECOVERY: u32 = 1 << 4;
/* The no-IOMMU posture holds: devices are claimed unconfined and reach all
 * of memory. An older kernel never takes it, so its zero reads true. */
pub const BOOT_DMA_UNCONFINED: u32 = 1 << 5;
/// A claim shared its isolation group with the device of another vendor driver:
/// each keeps its own IOMMU domain; their traffic to each other is unchecked.
pub const BOOT_GROUPS_SHARED: u32 = 1 << 6;
/// The kernel allows unconfined DMA only for boot controllers on its allowlist.
pub const BOOT_DMA_ALLOWLIST: u32 = 1 << 7;
/// Kernel setup keeps nothing on a disk: the installer does not start.
pub const BOOT_KEEPS_NOTHING: u32 = 1 << 8;
/// The disk the loader started from is not where it was read, so with no IOMMU
/// no storage controller may be claimed. An older kernel leaves it clear.
pub const BOOT_DISK_MISSING: u32 = 1 << 9;
/// Kernel setup has Network set to Off: no network driver starts, wired or
/// Wi-Fi. An older kernel leaves it clear.
pub const BOOT_NETWORK_OFF: u32 = 1 << 10;
/// Kernel setup has Network set to Wired only: no Wi-Fi driver starts.
pub const BOOT_WIFI_OFF: u32 = 1 << 11;
