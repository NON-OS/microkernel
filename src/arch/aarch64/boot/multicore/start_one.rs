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

//! Starting one secondary by whichever method the device tree gave it.

use crate::arch::aarch64::asm::{_aarch64_secondary_start, _aarch64_spin_table_start};
use crate::arch::aarch64::boot::info::BootInfo;
use crate::arch::aarch64::mmu::image_pa;
use crate::arch::aarch64::psci;

use super::{roster, spin_table, start_record};

/// Start the CPU at dense `index`: released from its spin table when firmware
/// parked it on one, powered on through PSCI otherwise.
pub(super) fn start(
    info: &BootInfo,
    index: usize,
    affinity: u64,
    stack_top: u64,
) -> Result<(), &'static [u8]> {
    // The release addresses are in the order of the tree, the index those of the roster.
    let release = roster::tree_index(index).and_then(|at| info.cpu_release.get(at).copied());
    let release = release.flatten();
    // The record first: the CPU looks for it as soon as it runs.
    let record = start_record::prepare(index, affinity, stack_top, release.unwrap_or(0))
        .ok_or(&b"no start record"[..])?;
    match release {
        Some(word) => release_parked(info, word),
        None => power_on(affinity, image_pa(record)),
    }
}

/// PSCI names a core by its MPIDR affinity. Passing the loop counter instead
/// only lands on the right core when a board has a single cluster numbered
/// from zero.
fn power_on(affinity: u64, record: u64) -> Result<(), &'static [u8]> {
    // Physical: the CPU starts with its MMU off.
    let entry = image_pa(_aarch64_secondary_start as unsafe extern "C" fn() as usize as u64);
    psci::cpu_on(affinity, entry, record).map_err(|_| &b"PSCI CPU_ON refused it"[..])
}

fn release_parked(info: &BootInfo, word: u64) -> Result<(), &'static [u8]> {
    let entry = image_pa(_aarch64_spin_table_start as unsafe extern "C" fn() as usize as u64);
    spin_table::release(info, word, entry)
}
