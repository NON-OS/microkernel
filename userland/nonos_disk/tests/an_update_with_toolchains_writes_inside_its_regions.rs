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

//! An update of a disk with a tools partition writes inside the tools
//! partition, the store and the boot partition alone, never the table,
//! the plan or the data, whatever becomes of its toolchains: copied, or
//! cleared, or one request failing anywhere. A failure before the list is
//! settled ends the update with the list cleared, the boot partition as it
//! was, and the disk one an update takes again (adr/0024, update).

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/files.rs"]
mod files;
#[path = "common/install_run.rs"]
mod install_run;
#[path = "common/install_target.rs"]
mod install_target;
#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/newer.rs"]
mod newer;
#[path = "common/tools_fault.rs"]
mod tools_fault;
#[path = "common/tools_install.rs"]
mod tools_install;
#[path = "common/tools_keep.rs"]
mod tools_keep;
#[path = "common/tools_listed.rs"]
mod tools_listed;
#[path = "common/tools_served.rs"]
mod tools_served;
#[path = "common/tools_started.rs"]
mod tools_started;
#[path = "common/tools_stick.rs"]
mod tools_stick;
#[path = "common/tools_update.rs"]
mod tools_update;
#[path = "common/update_faults.rs"]
mod update_faults;

use nonos_disk::ToolsRefusal;
use tools_fault::Fault;
use tools_update::newer_stick;
use update_faults::run;

#[test]
fn every_update_writes_inside_its_regions() {
    let mut empty = newer_stick();
    empty.files.clear();
    let mut bad = newer_stick();
    bad.refuse = Some((0, 1 << 20, -74));
    let no = Err(ToolsRefusal::KeptUnknown);
    let runs = [
        (vec![], empty),
        (vec![], bad),
        (vec![no], newer_stick()),
        (vec![Ok(()), no], newer_stick()),
    ];
    runs.into_iter().for_each(|(gates, s)| _ = run(None, gates, s));
}

#[test]
fn an_update_failing_at_any_write_or_flush_keeps_to_its_regions() {
    let [writes, flushes, reads] = run(None, vec![], newer_stick()).counts;
    assert!(writes > 8 && flushes > 4 && reads > 8, "{writes} {flushes} {reads}");
    let faults = (0..writes)
        .flat_map(|n| [Fault::WriteLands(n), Fault::WriteLost(n), Fault::WriteDropped(n)])
        .chain((0..flushes).map(Fault::Flush));
    for fault in faults {
        run(Some(fault), vec![], newer_stick());
    }
}

#[test]
fn an_update_that_clears_failing_at_any_request_keeps_to_its_regions() {
    let refused = || vec![Ok(()), Err(ToolsRefusal::SharesKept)];
    let [writes, flushes, reads] = run(None, refused(), newer_stick()).counts;
    let faults = (0..writes)
        .flat_map(|n| [Fault::WriteLands(n), Fault::WriteLost(n), Fault::WriteDropped(n)])
        .chain((0..flushes).map(Fault::Flush))
        .chain((0..reads).map(Fault::Read));
    for fault in faults {
        run(Some(fault), refused(), newer_stick());
    }
}

#[test]
fn an_update_failing_at_any_read_keeps_to_its_regions() {
    let [_, _, reads] = run(None, vec![], newer_stick()).counts;
    for n in 0..reads {
        run(Some(Fault::Read(n)), vec![], newer_stick());
    }
}
