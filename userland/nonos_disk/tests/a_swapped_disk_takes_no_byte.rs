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

//! A disk swapped in under an install at any write, of a fresh install
//! with or without toolchains, one that drops them at the copy, or an
//! update, takes no byte: the install answers that the disk changed, then
//! the same for good. A disk the scan checks now refuse takes none either.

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
#[path = "common/swap_every.rs"]
mod swap_every;
#[path = "common/swap_fresh.rs"]
mod swap_fresh;
#[path = "common/tools_started.rs"]
mod tools_started;
#[path = "common/tools_stick.rs"]
mod tools_stick;

use mem_disk::MemDisk;
use nonos_disk::MIN_DISK_SECTORS;
use nonos_disk::{BlockSink, Plan, StoreImage, ToolsRefusal, WriteError};
use swap_disk::SwapDisk;
use swap_every::every_swap;
use swap_fresh::{fresh, leak, other, TOTAL};

#[test]
fn a_fresh_install_writes_nothing_to_a_disk_swapped_in() {
    let (blank, windows) = (|| MemDisk::new(TOTAL), other);
    every_swap(&fresh(false, vec![]), &blank, &windows, &mut no_stick::NoStick, 1 << 22);
    every_swap(&fresh(false, vec![]), &windows, &blank, &mut no_stick::NoStick, 1 << 22);
}

#[test]
fn an_install_with_tools_writes_nothing_to_a_disk_swapped_in() {
    let (blank, windows) = (|| MemDisk::new(TOTAL), other);
    let mut stick = tools_stick::stick();
    every_swap(&fresh(true, vec![]), &blank, &windows, &mut stick, 1 << 22);
    let dropped = fresh(true, vec![Ok(()), Err(ToolsRefusal::KeptUnknown)]);
    every_swap(&dropped, &blank, &windows, &mut stick, 1 << 22);
}

#[test]
fn a_swap_after_the_marker_alone_is_seen() {
    let (blank, windows) = (|| MemDisk::new(TOTAL), other);
    let start = fresh(false, vec![]);
    let mut install = start(SwapDisk::new(blank(), windows(), 1));
    install.target_mut().disk.armed = true;
    let mut source = no_stick::NoStick;
    install.step(&mut source, 512).expect("the marker");
    assert_eq!(install.step(&mut source, 512).err(), Some(WriteError::TargetChanged));
    assert!(install.target_mut().disk.b.written == windows().written);
}

#[test]
fn an_update_writes_nothing_to_a_disk_swapped_in() {
    let f = leak(newer::newer());
    let image = files::image(f);
    let (_, found) = keep_disk::installed(MIN_DISK_SECTORS, StoreImage::empty(), 2);
    let installed = || keep_disk::installed(MIN_DISK_SECTORS, StoreImage::empty(), 2).0;
    let other = || {
        let mut d = installed();
        d.write_at(MIN_DISK_SECTORS - 2, &[0x77; 512]).unwrap();
        d
    };
    let start = move |disk| {
        let plan = Plan::keep(&found, &image, StoreImage::empty(), entropy::ENTROPY).unwrap();
        install_update::updating(plan, disk, &mut no_stick::NoStick)
    };
    every_swap(&start, &installed, &other, &mut no_stick::NoStick, 1 << 22);
}

#[test]
fn a_disk_the_scan_checks_refuse_takes_no_byte() {
    let mut install = fresh(false, vec![])(SwapDisk::new(MemDisk::new(TOTAL), other(), 9));
    install.target_mut().check = Err(WriteError::TargetKept);
    let e = install.step(&mut no_stick::NoStick, 1 << 22).err();
    assert_eq!(e, Some(WriteError::TargetKept));
    assert_eq!(install.step(&mut no_stick::NoStick, 1 << 22).err(), e);
    assert_eq!(install.target_mut().disk.writes, 0);
}
