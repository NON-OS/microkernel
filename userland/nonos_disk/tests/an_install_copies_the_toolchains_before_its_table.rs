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

//! An install whose gate passes at the plan and at the copy writes the
//! region of the stick into its tools partition before the store, the
//! disk plan and the table, so a table that names the partition names a
//! region already down and read back. The read-back of the install then
//! checks the list landed, and the kernel serves every bundle.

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
#[path = "common/tools_install.rs"]
mod tools_install;
#[path = "common/tools_served.rs"]
mod tools_served;
#[path = "common/tools_started.rs"]
mod tools_started;
#[path = "common/tools_stick.rs"]
mod tools_stick;
#[path = "common/tools_target.rs"]
mod tools_target;

use install_target::target;
use nonos_disk::{verify, Toolchains, WriteError};
use nonos_disk::{MIN_DISK_SECTORS, TOOLS_SECTORS};
use nonos_disk_map::{PLAN_LBA, STORE_BASE_LBA};
use tools_target::Target;

const TOTAL: u64 = MIN_DISK_SECTORS + TOOLS_SECTORS;

#[test]
fn the_region_lands_before_the_store_the_plan_and_the_table() {
    let f = files::files();
    let image = files::image(&f);
    let mut stick = tools_stick::stick();
    let mut install = tools_started::started(target(Target::new(TOTAL)), &image, &mut stick);
    let r = install_run::run(&mut install, &mut stick).expect("the install");
    assert_eq!(install.toolchains(), Toolchains::Copied);
    assert_eq!(install.target_mut().asked, 2, "the gate is asked at the plan and at the copy");
    let tools = r.layout.tools.expect("a tools partition");
    let writes = install.target_mut().disk.writes();
    let last = |lba: u64| writes.iter().rposition(|w| w.0 == lba).expect("a write");
    let last_copy = writes.iter().rposition(|w| tools.contains(w.0)).expect("copy writes");
    let store = writes.iter().position(|w| w.0 == STORE_BASE_LBA + 1);
    assert!(last_copy < store.expect("the store"), "the copy before the store");
    assert!(last_copy < last(STORE_BASE_LBA), "the copy before the store header");
    assert!(last_copy < last(PLAN_LBA), "the copy before the plan");
    for lba in [r.layout.backup_array_lba, r.layout.backup_header_lba, 2, 0, 1] {
        assert!(last_copy < last(lba), "the copy before the table at {lba}");
    }
    let disk = &install.target_mut().disk.disk;
    let mut plain = mem_disk::MemDisk::new(TOTAL);
    tools_install::install_with_tools(&mut plain, &image);
    assert!(plain.written == disk.written, "the same disk on any target");
    let names = tools_served::served(disk, tools.first, tools.sectors, &stick.records());
    assert_eq!(names.expect("the list"), ["go", "llvm", "rust"]);
    let sink = &mut install.target_mut().disk;
    assert!(verify(sink, &r, &mut |_| {}).is_ok(), "the install reads back");
    assert!(r.bytes_written > install.session().total_bytes(), "the copy is counted");
}

#[test]
fn the_read_back_checks_the_list_that_landed() {
    let f = files::files();
    let image = files::image(&f);
    let mut stick = tools_stick::stick();
    let mut install = tools_started::started(target(Target::new(TOTAL)), &image, &mut stick);
    let r = install_run::run(&mut install, &mut stick).expect("the install");
    let tools = r.layout.tools.expect("a tools partition");
    install.target_mut().disk.corrupt = Some(tools.first);
    let sink = &mut install.target_mut().disk;
    let read = verify(sink, &r, &mut |_| {});
    assert_eq!(read.err(), Some(WriteError::Mismatch { lba: tools.first }));
}
