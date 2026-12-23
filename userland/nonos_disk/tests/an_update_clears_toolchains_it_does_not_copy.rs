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

//! An update of a disk with a tools partition that copies no region
//! clears its list and goes on, so no bundle of the older release is
//! served with the newer kernel (adr/0024, update): the gate refusing at
//! the plan or at the copy, a stick that lists nothing or fails its
//! listing, and a copy that fails on what the stick served. A disk with
//! no tools partition gets none.

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/files.rs"]
mod files;
#[path = "common/install_run.rs"]
mod install_run;
#[path = "common/install_target.rs"]
mod install_target;
#[path = "common/keep_disk.rs"]
mod keep_disk;
#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/newer.rs"]
mod newer;
#[path = "common/no_stick.rs"]
mod no_stick;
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

use nonos_disk::{verify, InstallProgress, NoTools, StoreImage, Toolchains};
use nonos_disk::{ToolsError, ToolsRefusal, MIN_DISK_SECTORS};
use tools_listed::{served, unlisted};
use tools_stick::{stick, Stick};
use tools_update::{kept, newer_stick, updating};

const EBADMSG: i64 = -74;

/// The update run to its end; what it reports of the toolchains.
fn cleared(gates: Vec<Result<(), ToolsRefusal>>, mut s: Stick) -> Toolchains {
    let (disk, found) = kept();
    let mut u = updating(&found, disk, gates, &mut s);
    let mut said = None;
    let receipt = loop {
        match u.step(&mut s, 1 << 22).expect("a step") {
            InstallProgress::ToolsCleared(why) => said = Some(why),
            InstallProgress::Done(r) => break r,
            _ => {}
        }
    };
    let toolchains = u.toolchains();
    assert_eq!(Some(toolchains), said.map(Toolchains::Cleared), "said as it was done");
    let mut disk = u.into_target().disk;
    assert!(unlisted(&disk, &found));
    for records in [stick().records(), newer_stick().records()] {
        assert!(served(&disk, &found, &records).is_empty());
    }
    assert!(verify(&mut disk, &receipt, &mut |_| {}).is_ok());
    toolchains
}

#[test]
fn every_update_that_copies_nothing_clears_the_list() {
    let other = ToolsRefusal::OtherKernel;
    let why = |c: Toolchains| match c {
        Toolchains::Cleared(why) => why,
        c => panic!("{c:?}"),
    };
    assert_eq!(why(cleared(vec![Err(other)], newer_stick())), NoTools::Refused(other));
    let at_copy = cleared(vec![Ok(()), Err(ToolsRefusal::SharesKept)], newer_stick());
    assert_eq!(why(at_copy), NoTools::RefusedAtCopy(ToolsRefusal::SharesKept));
    let mut empty = newer_stick();
    empty.files.clear();
    assert_eq!(why(cleared(vec![], empty)), NoTools::Unlisted);
    let mut failing = newer_stick();
    failing.list_fails = Some((1, -5));
    assert_eq!(why(cleared(vec![], failing)), NoTools::Unread(ToolsError::List(-5)));
    let mut bad = newer_stick();
    bad.refuse = Some((0, 1 << 20, EBADMSG));
    let read = cleared(vec![], bad);
    assert!(matches!(why(read), NoTools::Unread(ToolsError::Read(_, EBADMSG))), "{read:?}");
}

#[test]
fn a_disk_with_no_tools_partition_gets_none() {
    let (disk, found) = keep_disk::installed(MIN_DISK_SECTORS, StoreImage::empty(), 2);
    let mut u = updating(&found, disk, vec![], &mut no_stick::NoStick);
    assert_eq!(u.toolchains(), Toolchains::Without(NoTools::NoPartition));
    install_run::run(&mut u, &mut no_stick::NoStick).expect("the update");
    assert_eq!(
        (u.toolchains(), u.target_mut().asked),
        (Toolchains::Without(NoTools::NoPartition), 0)
    );
}
