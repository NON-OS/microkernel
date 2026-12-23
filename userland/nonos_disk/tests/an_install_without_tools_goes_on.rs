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

//! A plan whose gate refuses, whose stick lists nothing or a listing that
//! fails, or whose disk is too small for the partition, is a plan with no
//! tools partition, and the install runs to its end and reads back. A disk
//! that is no longer the one scanned, or that this boot now runs from, is
//! refused before any write, as is a region that does not go with its plan.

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
#[path = "common/tools_stick.rs"]
mod tools_stick;

use install_target::{target, TestTarget};
use mem_disk::MemDisk;
use nonos_disk::{plan_install, verify, BlockSink, Install, NoTools, Plan, Planned, StoreImage};
use nonos_disk::{Toolchains, ToolsError, ToolsRefusal, ToolsSource, WriteError};
use nonos_disk::{MIN_DISK_SECTORS, TOOLS_SECTORS};

const TOTAL: u64 = MIN_DISK_SECTORS + TOOLS_SECTORS;

fn plan(
    t: &mut TestTarget<MemDisk>,
    stick: &mut dyn ToolsSource,
) -> Result<Planned<'static>, WriteError> {
    let f = Box::leak(Box::new(files::files()));
    let image = files::image(f);
    plan_install(&image, StoreImage::empty(), entropy::ENTROPY, t, stick)
}

fn without(mut t: TestTarget<MemDisk>, stick: &mut dyn ToolsSource, why: NoTools) {
    let planned = plan(&mut t, stick).expect("a plan");
    assert!(planned.tools.is_none() && planned.plan.layout.tools.is_none());
    assert_eq!(planned.without, Some(why));
    let mut install = Install::new(planned, t).expect("an install");
    let r = install_run::run(&mut install, stick).expect("the install goes on");
    assert_eq!(r.layout.tools, None);
    assert_eq!(install.toolchains(), Toolchains::Without(why));
    assert!(verify(&mut install.target_mut().disk, &r, &mut |_| {}).is_ok());
}

#[test]
fn a_gate_refused_at_the_plan_installs_without_tools() {
    for why in [ToolsRefusal::OtherKernel, ToolsRefusal::SharesKept, ToolsRefusal::Unmeasured(-1)] {
        let mut t = target(MemDisk::new(TOTAL));
        t.gates = vec![Err(why)];
        let mut stick = tools_stick::stick();
        assert!(!stick.records().is_empty(), "the stick lists bundles");
        without(t, &mut stick, NoTools::Refused(why));
    }
}

#[test]
fn a_stick_with_nothing_to_copy_installs_without_tools() {
    without(target(MemDisk::new(TOTAL)), &mut no_stick::NoStick, NoTools::Unlisted);
    let mut stick = tools_stick::stick();
    stick.list_fails = Some((1, -5));
    without(target(MemDisk::new(TOTAL)), &mut stick, NoTools::Unread(ToolsError::List(-5)));
}

#[test]
fn a_disk_too_small_for_tools_installs_without_them() {
    let t = target(MemDisk::new(MIN_DISK_SECTORS));
    without(t, &mut tools_stick::stick(), NoTools::TooSmall);
}

#[test]
fn a_disk_not_the_one_scanned_is_refused_at_the_plan() {
    let mut t = target(MemDisk::new(TOTAL));
    t.disk.write_at(TOTAL - 1, &[1; 512]).unwrap();
    let planned = plan(&mut t, &mut tools_stick::stick());
    assert_eq!(planned.err(), Some(WriteError::TargetChanged));
    let mut t = target(MemDisk::new(TOTAL));
    t.check = Err(WriteError::TargetKept);
    let planned = plan(&mut t, &mut tools_stick::stick());
    assert_eq!(planned.err(), Some(WriteError::TargetKept));
    assert_eq!(t.asked, 0, "no gate is asked of a disk refused");
}

#[test]
fn a_region_that_does_not_go_with_its_plan_is_refused() {
    let f = files::files();
    let image = files::image(&f);
    let tools = plan(&mut target(MemDisk::new(TOTAL)), &mut tools_stick::stick()).unwrap().tools;
    let with = Plan::with_tools(TOTAL, &image, StoreImage::empty(), entropy::ENTROPY).unwrap();
    let bare = Planned { plan: with, tools: None, without: Some(NoTools::Unlisted) };
    let refused = Install::new(bare, target(MemDisk::new(TOTAL))).err();
    assert_eq!(refused, Some(WriteError::ToolsUndecided));
    let new = Plan::new(TOTAL, &image, StoreImage::empty(), entropy::ENTROPY).unwrap();
    let extra = Planned { plan: new, tools, without: None };
    let refused = Install::new(extra, target(MemDisk::new(TOTAL))).err();
    assert_eq!(refused, Some(WriteError::ToolsUndecided));
}
