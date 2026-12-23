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

//! An update writes none of the sectors of the print, so a write of it that
//! fails as the disk is pulled is checked again against the print: a disk
//! swapped in under it is named a swap, not a failed write of the disk
//! chosen, at every write of the update.

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/files.rs"]
mod files;
#[path = "common/install_run.rs"]
mod install_run;
#[path = "common/install_target.rs"]
mod install_target;
#[path = "common/install_update.rs"]
mod install_update;
#[path = "common/keep_disk.rs"]
mod keep_disk;
#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/newer.rs"]
mod newer;
#[path = "common/no_stick.rs"]
mod no_stick;
#[path = "common/swap_disk.rs"]
mod swap_disk;

use install_target::TestTarget;
use nonos_disk::{BlockSink, Install, Plan, StoreImage, WriteError, MIN_DISK_SECTORS};
use swap_disk::SwapDisk;

fn update(after: usize) -> Install<'static, TestTarget<SwapDisk>> {
    let image = files::image(Box::leak(Box::new(newer::newer())));
    let (_, found) = keep_disk::installed(MIN_DISK_SECTORS, StoreImage::empty(), 2);
    let installed = || keep_disk::installed(MIN_DISK_SECTORS, StoreImage::empty(), 2).0;
    let mut other = installed();
    other.write_at(MIN_DISK_SECTORS - 2, &[0x77; 512]).unwrap();
    let plan = Plan::keep(&found, &image, StoreImage::empty(), entropy::ENTROPY).unwrap();
    let mut disk = SwapDisk::new(installed(), other, after);
    disk.fail_first = true;
    let mut install = install_update::updating(plan, disk, &mut no_stick::NoStick);
    install.target_mut().disk.armed = true;
    install
}

#[test]
fn an_update_write_failing_on_a_swapped_disk_is_named() {
    let mut whole = update(usize::MAX);
    install_run::run(&mut whole, &mut no_stick::NoStick).expect("the update with no swap");
    let writes = whole.target_mut().disk.writes;
    assert!(writes > 4, "{writes} writes");
    for after in 1..writes {
        let mut install = update(after);
        let e = install_run::run(&mut install, &mut no_stick::NoStick).err();
        assert_eq!(e, Some(WriteError::TargetChanged), "the write after {after}");
    }
}
