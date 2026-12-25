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

//! CPU topology from CPUID, corrected by the ACPI MADT.
//!
//! CPUID describes what one package can do; the MADT lists what the firmware
//! actually enabled, which is the smaller and truer number on a machine with
//! cores disabled or a socket unpopulated.

extern crate alloc;

mod leaves;
mod named;
mod plan;
mod words;

use alloc::vec::Vec;

use super::super::types::CpuTopology;
use crate::smp::MAX_CPUS;
use leaves::{cpuid, via_leaf_04, via_leaf_0b};

pub(super) fn detect() -> (CpuTopology, Vec<u32>) {
    let mut topology = CpuTopology {
        logical_cpus: 1,
        physical_cores: 1,
        numa_nodes: 1,
        hyperthreading: false,
        x2apic: false,
    };

    let (max_basic, ..) = cpuid(0, 0);
    let (_, _, ecx, edx) = cpuid(1, 0);
    topology.x2apic = ecx & (1 << 21) != 0;
    topology.hyperthreading = edx & (1 << 28) != 0;

    topology.logical_cpus = if max_basic >= 0x0B {
        via_leaf_0b(&mut topology)
    } else if max_basic >= 0x04 {
        via_leaf_04(&mut topology)
    } else if max_basic >= 0x01 {
        (((cpuid(1, 0).1) >> 16) & 0xFF).max(1) as usize
    } else {
        1
    };

    // The count is what will actually be started, plus this CPU: the MADT's
    // enabled entries after the planner has dropped duplicates, reserved-id entries,
    // unaddressable ids and anything past MAX_CPUS. With no MADT it is one.
    // Only leaf 0B counts the package's logical processors; the older
    // leaves give the most ids it could have, which may be more.
    let aps = secondaries(topology.logical_cpus, max_basic >= 0x0B);
    topology.logical_cpus = (aps.len() + 1).min(MAX_CPUS);

    (topology, aps)
}

/// Every processor the MADT says to start, by APIC id, except this one.
/// Without a MADT nothing says which APIC ids are processors the firmware
/// enabled, so none is guessed: this CPU runs alone, and the line says so.
fn secondaries(cpuid_cpus: usize, counted: bool) -> Vec<u32> {
    let own = crate::arch::interrupt_controller::local_id();
    let processors = crate::arch::x86_64::acpi::processors();
    if processors.is_empty() {
        let mut l = crate::sys::serial::Line::new();
        l.str(words::ONE_CPU).str(b" (the processor reports ");
        l.dec(cpuid_cpus as u64).str(b"; none is started that the firmware does not name)");
        l.end();
        return Vec::new();
    }
    let entries: Vec<plan::MadtCpu> = processors
        .iter()
        .map(|p| plan::MadtCpu {
            apic_id: p.apic_id,
            enabled: p.enabled,
            x2apic_entry: p.is_x2apic,
        })
        .collect();
    let x2apic_mode = crate::sys::apic::lapic_state().is_some_and(|(x2, _)| x2);
    let mut aps = Vec::new();
    let counts = plan::plan(&entries, own, x2apic_mode, MAX_CPUS, |id| aps.push(id));

    let mut l = crate::sys::serial::Line::new();
    l.str(b"[SMP] madt aps=").dec(counts.accepted as u64);
    l.str(b" disabled=").dec(counts.disabled as u64);
    l.str(b" duplicate=").dec(counts.duplicate as u64);
    l.str(b" invalid=").dec(counts.invalid as u64);
    l.str(b" unaddressable=").dec(counts.unaddressable as u64);
    l.str(b" over_limit=").dec(counts.over_limit as u64);
    l.end();
    for id in named::turned_off(&entries) {
        crate::log_warn!("[SMP] the processor with APIC id {} {}", id, words::TURNED_OFF);
    }
    if let Some((n, named)) = named::fewer_named(cpuid_cpus, &entries, own).filter(|_| counted) {
        crate::log_warn!("[SMP] {} ({} counted, {} named)", words::NAMED_FEWER, n, named);
    }
    if counts.over_limit > 0 {
        crate::log_warn!("[SMP] {} {} {}", counts.over_limit, words::PAST_LIMIT, MAX_CPUS);
    }
    if counts.unaddressable > 0 {
        crate::log_warn!("[SMP] {} {}", counts.unaddressable, words::UNREACHABLE);
    }
    aps
}
