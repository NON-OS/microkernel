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

//! A removal of a disk with a tools partition clears its list, before the
//! tables and after the rest, and leaves the bundles past it. A tools entry
//! an update would not keep is never written to: such a disk is refused.

#[path = "common/gpt_sweep/crc.rs"]
mod crc;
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
#[path = "common/table_edit.rs"]
mod table_edit;
#[path = "common/tools_install.rs"]
mod tools_install;
#[path = "common/tools_keep.rs"]
mod tools_keep;
#[path = "common/tools_started.rs"]
mod tools_started;
#[path = "common/tools_stick.rs"]
mod tools_stick;

use nonos_disk::{removal, remove, BlockSink, RemoveError, MIN_DISK_SECTORS, TOOLS_SECTORS};
use table_edit::{edit, shift};

#[test]
fn the_list_is_cleared_and_the_bundles_left() {
    let (mut disk, found) = tools_keep::tools_disk(MIN_DISK_SECTORS + TOOLS_SECTORS);
    let tools = found.layout.tools.expect("a tools partition");
    disk.write_at(tools.first, &[0x6E; 16 * 512]).unwrap();
    let runs = removal(&mut disk).expect("a removal").runs;
    let at = runs.iter().position(|&r| r == (tools.first, 8)).expect("the list is cleared");
    assert_eq!(runs.len() - at, 3, "after the rest, before both tables");
    remove(&mut disk).expect("the removal");
    assert!(disk.read_sectors(tools.first, 8).iter().all(|&b| b == 0));
    assert!(disk.read_sectors(tools.first + 8, 8).iter().all(|&b| b == 0x6E));
}

#[test]
fn a_tools_entry_off_the_layout_is_refused() {
    let (mut disk, _) = tools_keep::tools_disk(MIN_DISK_SECTORS + TOOLS_SECTORS);
    edit(&mut disk, |_, a| shift(a, 3 * 128 + 40, -2048));
    assert!(matches!(removal(&mut disk), Err(RemoveError::NotNonos)));
}
