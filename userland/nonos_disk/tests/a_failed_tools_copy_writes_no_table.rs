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

//! A copy that fails ends the install before the store, the disk plan and
//! the table: no kernel takes the disk and no firmware reads a table on
//! it. The error is the last word: every later step answers it again and
//! writes nothing, and the failure names the copy.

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
#[path = "common/tools_started.rs"]
mod tools_started;
#[path = "common/tools_stick.rs"]
mod tools_stick;
#[path = "common/tools_target.rs"]
mod tools_target;

use install_target::{target, TestTarget};
use nonos_disk::{Attempt, Install, InstallProgress, SinkError, ToolsError, WriteError};
use nonos_disk::{MIN_DISK_SECTORS, TOOLS_SECTORS};
use nonos_disk_map::{PLAN_LBA, STORE_BASE_LBA};
use tools_stick::Stick;
use tools_target::Target;

const TOTAL: u64 = MIN_DISK_SECTORS + TOOLS_SECTORS;

fn failed(mut install: Install<'_, TestTarget<Target>>, stick: &mut Stick) -> WriteError {
    let e = install_run::run(&mut install, stick).err().expect("the install fails");
    assert_eq!(install.last_attempt(), Some(Attempt::Tools));
    let t = install.target_mut();
    let ops = t.disk.ops.len();
    for _ in 0..3 {
        assert_eq!(install.step(stick, 1 << 22).err(), Some(e), "the error again");
    }
    let disk = &install.target_mut().disk;
    assert_eq!(disk.ops.len(), ops, "nothing more touched");
    for (lba, magic) in
        [(1, &b"EFI PART"[..]), (STORE_BASE_LBA, b"NONOSTR1"), (PLAN_LBA, b"NONOSDP1")]
    {
        assert_ne!(&disk.disk.read_sectors(lba, 1)[..8], magic, "no magic at {lba}");
    }
    assert_eq!(&disk.disk.read_sectors(TOTAL - 1, 1)[..8], &[0; 8], "no backup table");
    assert!(disk.writes().iter().all(|w| w.0 != 1), "no primary header was sent");
    e
}

#[test]
fn bytes_that_miss_their_root_end_the_install_before_its_table() {
    let f = files::files();
    let image = files::image(&f);
    let mut stick = tools_stick::stick();
    let install = tools_started::started(target(Target::new(TOTAL)), &image, &mut stick);
    stick.lie = Some((0, 100));
    let e = failed(install, &mut stick);
    assert!(matches!(e, WriteError::Tools(ToolsError::Root(_))), "{e:?}");
}

#[test]
fn a_disk_that_refuses_the_copy_ends_the_install_before_its_table() {
    let f = files::files();
    let image = files::image(&f);
    let mut stick = tools_stick::stick();
    let mut install = tools_started::started(target(Target::new(TOTAL)), &image, &mut stick);
    while !matches!(install.step(&mut stick, 1 << 22).unwrap(), InstallProgress::Copying { .. }) {}
    install.target_mut().disk.writes_left = Some(3);
    let e = failed(install, &mut stick);
    assert_eq!(e, WriteError::Tools(ToolsError::Sink(SinkError(-5))));
}
