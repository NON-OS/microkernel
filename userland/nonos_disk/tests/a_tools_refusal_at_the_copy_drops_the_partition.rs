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

//! A gate that passed at the plan and refuses at the copy drops the tools
//! partition before the store: the table, the disk plan and the
//! identifiers are those of a plan made without tools from the same
//! entropy, the install runs to its end and reads back, over a disk an
//! earlier install gave toolchains.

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
#[path = "common/no_stick.rs"]
mod no_stick;
#[path = "common/tools_install.rs"]
mod tools_install;
#[path = "common/tools_started.rs"]
mod tools_started;
#[path = "common/tools_stick.rs"]
mod tools_stick;

use install_target::target;
use mem_disk::MemDisk;
use nonos_disk::{verify, Install, InstallProgress, NoTools, Plan, Planned, StoreImage};
use nonos_disk::{Toolchains, ToolsRefusal, MIN_DISK_SECTORS, TOOLS_SECTORS};
use nonos_disk_map::PLAN_LBA;

const TOTAL: u64 = MIN_DISK_SECTORS + TOOLS_SECTORS;

#[test]
fn a_refusal_at_the_copy_writes_the_disk_a_plan_without_tools_writes() {
    let f = files::files();
    let image = files::image(&f);
    let why = ToolsRefusal::SharesKept;
    let mut old = MemDisk::new(TOTAL);
    tools_install::install_with_tools(&mut old, &image);
    let mut t = target(old);
    t.gates = vec![Ok(()), Err(why)];
    let mut stick = tools_stick::stick();
    let mut install = tools_started::started(t, &image, &mut stick);
    let mut dropped = None;
    let r = loop {
        match install.step(&mut stick, 1 << 22).expect("a step") {
            InstallProgress::ToolsDropped(w) => dropped = Some(w),
            InstallProgress::Copying { .. } | InstallProgress::ToolsLanded => panic!("no copy"),
            InstallProgress::Done(r) => break r,
            _ => {}
        }
    };
    assert_eq!(dropped, Some(why));
    assert_eq!(install.toolchains(), Toolchains::Without(NoTools::RefusedAtCopy(why)));
    assert_eq!(install.target_mut().asked, 2);
    assert!(verify(&mut install.target_mut().disk, &r, &mut |_| {}).is_ok());

    let plan = Plan::new(TOTAL, &image, StoreImage::empty(), entropy::ENTROPY).unwrap();
    let planned = Planned { plan, tools: None, without: Some(NoTools::Unlisted) };
    let mut plain = Install::new(planned, target(MemDisk::new(TOTAL))).unwrap();
    let want = install_run::run(&mut plain, &mut no_stick::NoStick).unwrap();
    assert_eq!(
        (r.layout, r.partitions, r.disk_guid),
        (want.layout, want.partitions, want.disk_guid)
    );
    let (a, b) = (&install.target_mut().disk, &plain.target_mut().disk);
    for (lba, n) in [(0, 34), (PLAN_LBA, 1), (TOTAL - 33, 33)] {
        assert_eq!(a.read_sectors(lba, n), b.read_sectors(lba, n), "the sectors at {lba}");
    }
}
