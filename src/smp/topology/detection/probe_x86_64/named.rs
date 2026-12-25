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

//! What the boot names of the MADT's processors besides the ones it starts
//! (`plan`): those the table turns off, and a table naming fewer than the
//! chip counts. Kept apart from `plan`, which is extracted, and pure: the
//! host proofs mount this file as it is.

use super::plan::MadtCpu;

/// The APIC ids the firmware lists turned off, in MADT order, each once:
/// the processors the boot names as not started.
pub(crate) fn turned_off(entries: &[MadtCpu]) -> impl Iterator<Item = u32> + '_ {
    entries.iter().enumerate().filter_map(|(i, e)| {
        let seen = entries[..i].iter().any(|p| !p.enabled && p.apic_id == e.apic_id);
        (!e.enabled && !seen).then_some(e.apic_id)
    })
}

/// When the processor counts more logical CPUs than the firmware's table
/// names (each real id once, turned off or not, the boot CPU's among them):
/// the two numbers. None when the table names as many or more.
pub(crate) fn fewer_named(counted: usize, entries: &[MadtCpu], own: u32) -> Option<(usize, usize)> {
    let real = |e: &MadtCpu| e.apic_id != if e.x2apic_entry { u32::MAX } else { 0xFF };
    let mut ids: alloc::vec::Vec<u32> =
        entries.iter().filter(|e| real(e)).map(|e| e.apic_id).chain([own]).collect();
    ids.sort_unstable();
    ids.dedup();
    (counted > ids.len()).then_some((counted, ids.len()))
}
