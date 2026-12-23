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

//! An update is started only with what `plan_update` pairs with its plan:
//! a region its tools partition holds, or a reason to clear its list; on
//! a disk with no tools partition, the reason that it has none. Any other
//! pairing is refused before any write, so a plan made by hand can neither
//! skip the clear of an update nor copy past its partition.

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/files.rs"]
mod files;
#[path = "common/install_target.rs"]
mod install_target;
#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/tools_stick.rs"]
mod tools_stick;

use install_target::target;
use mem_disk::MemDisk;
use nonos_disk::{Extent, Install, NoTools, Plan, Planned, StoreImage, ToolsPlan, ToolsRefusal};
use nonos_disk::{MIN_DISK_SECTORS, TOOLS_SECTORS};

const TOTAL: u64 = MIN_DISK_SECTORS + TOOLS_SECTORS;

/// An update plan over the layout an install with tools gives, its tools
/// partition `tools`.
fn kept(tools: fn(Option<Extent>) -> Option<Extent>) -> Plan<'static> {
    let image = files::image(Box::leak(Box::new(files::files())));
    let mut plan = Plan::with_tools(TOTAL, &image, StoreImage::empty(), entropy::ENTROPY).unwrap();
    (plan.keep, plan.layout.tools) = (true, tools(plan.layout.tools));
    plan
}

fn region() -> ToolsPlan {
    let bytes = TOOLS_SECTORS * 512;
    let mut stick = tools_stick::stick();
    let region = ToolsPlan::read(&mut stick, bytes).unwrap().expect("a region");
    assert_eq!(region.bundles().len(), stick.records().len());
    region
}

fn started(plan: Plan<'static>, tools: Option<ToolsPlan>, without: Option<NoTools>) -> bool {
    Install::new(Planned { plan, tools, without }, target(MemDisk::new(TOTAL))).is_ok()
}

#[test]
fn an_update_starts_with_what_its_plan_holds_alone() {
    let (tools, none): (fn(_) -> _, fn(_) -> _) = (|t| t, |_| None);
    let refused = NoTools::Refused(ToolsRefusal::OtherKernel);
    let at_copy = NoTools::RefusedAtCopy(ToolsRefusal::OtherKernel);
    assert!(started(kept(tools), Some(region()), None));
    for why in [refused, NoTools::Unlisted] {
        assert!(started(kept(tools), None, Some(why)), "{why:?} clears");
        assert!(!started(kept(none), None, Some(why)), "{why:?} with no partition");
    }
    for why in [at_copy, NoTools::TooSmall, NoTools::NoPartition] {
        assert!(!started(kept(tools), None, Some(why)), "{why:?} over a partition");
    }
    assert!(started(kept(none), None, Some(NoTools::NoPartition)));
    assert!(!started(kept(none), Some(region()), None), "a region with no partition");
    assert!(!started(kept(tools), None, None), "neither");
    assert!(!started(kept(tools), Some(region()), Some(refused)), "both");
}

#[test]
fn a_fresh_install_starts_with_what_plan_install_gives_alone() {
    let fresh = || {
        let image = files::image(Box::leak(Box::new(files::files())));
        Plan::new(TOTAL, &image, StoreImage::empty(), entropy::ENTROPY).unwrap()
    };
    let at_copy = NoTools::RefusedAtCopy(ToolsRefusal::OtherKernel);
    for why in [NoTools::Unlisted, NoTools::TooSmall, NoTools::Refused(ToolsRefusal::OtherKernel)] {
        assert!(started(fresh(), None, Some(why)), "{why:?}");
    }
    for why in [at_copy, NoTools::NoPartition] {
        assert!(!started(fresh(), None, Some(why)), "{why:?} on a fresh plan");
    }
}

#[test]
fn a_region_past_its_partition_is_refused_before_any_write() {
    let small = kept(|t| t.map(|t| Extent::new(t.end() - 2048, 2048)));
    assert!(!started(small, Some(region()), None));
}
