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

//! An update of a disk with a tools partition, the gate passing at the
//! plan and at the copy, rewrites the region from the stick before its
//! first write of the boot partition or the store (adr/0024, update): the
//! kernel then serves the newer bundles and none of the older, and the
//! read-back of the update covers the list it wrote.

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
#[path = "common/tools_target.rs"]
mod tools_target;
#[path = "common/tools_update.rs"]
mod tools_update;

use nonos_disk::{verify, BlockSink, InstallProgress, Toolchains, WriteError};
use tools_listed::{served, unlisted};
use tools_stick::stick;
use tools_target::Target;
use tools_update::{kept, newer_stick, updating};

#[test]
fn the_region_is_rewritten_before_the_boot_partition_and_read_back() {
    let (disk, found) = kept();
    let tools = found.layout.tools.expect("a tools partition");
    assert_eq!(served(&disk, &found, &stick().records()), ["go", "llvm", "rust"]);
    assert!(!unlisted(&disk, &found));
    let mut t = Target::new(0);
    t.disk = disk;
    let mut s = newer_stick();
    let mut u = updating(&found, t, vec![], &mut s);
    let (mut landed, mut copying, mut writing) = (None, 0, 0);
    let receipt = loop {
        match u.step(&mut s, 1 << 22).expect("a step") {
            InstallProgress::Copying { .. } => copying += 1,
            InstallProgress::ToolsLanded => landed = Some(writing),
            InstallProgress::Writing { .. } | InstallProgress::TableWritten => writing += 1,
            InstallProgress::Done(r) => break r,
            InstallProgress::ToolsDropped(_) | InstallProgress::ToolsCleared(_) => panic!("kept"),
        }
    };
    assert_eq!((landed, copying > 3), (Some(0), true), "copied before any other write");
    assert_eq!((u.toolchains(), u.target_mut().asked), (Toolchains::Copied, 2));
    let target = u.into_target().disk;
    let inside = |&(lba, _): &(u64, usize)| lba >= tools.first && lba < tools.end();
    let writes = target.writes();
    let last_tools = writes.iter().rposition(inside).expect("a tools write");
    let first_other = writes.iter().position(|w| !inside(w)).expect("a system write");
    assert!(last_tools < first_other, "every tools write before the boot partition");
    let mut disk = target.disk;
    assert_eq!(served(&disk, &found, &newer_stick().records()), ["go", "rust", "zig"]);
    assert!(served(&disk, &found, &stick().records()).is_empty(), "no older bundle");
    assert!(verify(&mut disk, &receipt, &mut |_| {}).is_ok());
    let mut bad = disk.read_sectors(tools.first, 1);
    bad[16] ^= 1;
    disk.write_at(tools.first, &bad).unwrap();
    let e = verify(&mut disk, &receipt, &mut |_| {}).err();
    assert_eq!(e, Some(WriteError::Mismatch { lba: tools.first }), "the list is read back");
}
