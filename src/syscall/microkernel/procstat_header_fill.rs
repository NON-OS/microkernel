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

//! Filling the `ProcStatHeader` from the accounting totals, the allocators
//! and the scheduler, at the moment of the call.

use super::procstat_header::{ProcStatHeader, PROC_STAT_VERSION};
use crate::process::accounting;

pub(super) fn header_for(count: u32, now_ms: u64) -> ProcStatHeader {
    let totals = accounting::totals();
    let heap = crate::memory::heap::get_heap_stats();
    let free_frames = crate::memory::phys::allocator::phys_total_free_frames() as u64;
    ProcStatHeader {
        total_ticks: crate::interrupts::timer::state::get_ticks(),
        count,
        version: PROC_STAT_VERSION,
        mem_total_kb: crate::memory::phys::allocator::phys_total_memory() / 1024,
        load_avg_fixed: crate::process::scheduler::loadavg::load_averages_fixed(),
        idle_ticks: accounting::idle_ticks(),
        mem_free_kb: free_frames * 4,
        heap_used_kb: heap.current_usage as u64 / 1024,
        heap_total_kb: heap.total_size as u64 / 1024,
        uptime_ms: now_ms,
        context_switches: totals.switches,
        syscalls: totals.syscalls,
        ipc_messages: totals.ipc_messages,
        interrupts: totals.interrupts,
        faults: totals.faults,
        cpus_online: crate::smp::cpus_online() as u32,
        boot_flags: super::procstat_boot::flags(),
        user_ticks: totals.user_ticks,
        kernel_ticks: totals.kernel_ticks,
        largest_free_kb: crate::memory::phys::allocator::phys_largest_free_run() as u64 * 4,
        heap_peak_kb: heap.peak_usage as u64 / 1024,
        heap_allocs: heap.allocation_count as u64,
        apps_present: crate::userspace::init::APPS_PRESENT,
        apps_off: crate::userspace::init::apps_off(),
    }
}

/// `h` as a program this machine built is shown it: the size and the time
/// of the machine, which std and the C library read, and none of the
/// counters that rise with the work of other processes, the timing channel
/// procstat_redact.rs names (ADR 0006, the proc macro page). Every field is
/// named, so a field added to the header is a choice made here.
pub(super) fn for_local_build(h: &ProcStatHeader) -> ProcStatHeader {
    ProcStatHeader {
        total_ticks: h.total_ticks,
        count: h.count,
        version: h.version,
        mem_total_kb: h.mem_total_kb,
        load_avg_fixed: [0; 3],
        idle_ticks: 0,
        mem_free_kb: 0,
        heap_used_kb: 0,
        heap_total_kb: 0,
        uptime_ms: h.uptime_ms,
        context_switches: 0,
        syscalls: 0,
        ipc_messages: 0,
        interrupts: 0,
        faults: 0,
        cpus_online: h.cpus_online,
        boot_flags: 0,
        user_ticks: 0,
        kernel_ticks: 0,
        largest_free_kb: 0,
        heap_peak_kb: 0,
        heap_allocs: 0,
        apps_present: 0,
        apps_off: 0,
    }
}
