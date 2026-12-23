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

//! A disk swapped in under an update of a disk with a tools partition, at
//! any write, the copy and the clear of its list among them, takes no
//! byte: each write of the update is checked against the print of the disk
//! chosen first (adr/0024, update), and the update answers that the disk
//! changed, then the same for good. A disk whose volume is no longer ready
//! to keep since the plan takes none either, before the copy.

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
#[path = "common/swap_disk.rs"]
mod swap_disk;
#[path = "common/swap_every.rs"]
mod swap_every;
#[path = "common/tools_install.rs"]
mod tools_install;
#[path = "common/tools_keep.rs"]
mod tools_keep;
#[path = "common/tools_started.rs"]
mod tools_started;
#[path = "common/tools_stick.rs"]
mod tools_stick;
#[path = "common/tools_update.rs"]
mod tools_update;

use nonos_disk::{BlockSink, ToolsRefusal, WriteError};
use nonos_disk_map::KEY_LBA;
use swap_every::every_swap;
use tools_update::{kept, newer_stick, updating, TOTAL};

fn other() -> mem_disk::MemDisk {
    let mut d = kept().0;
    d.write_at(TOTAL - 2, &[0x77; 512]).unwrap();
    d
}

#[test]
fn an_update_that_copies_writes_nothing_to_a_disk_swapped_in() {
    let found = kept().1;
    let start = move |disk| updating(&found, disk, vec![], &mut newer_stick());
    every_swap(&start, &|| kept().0, &other, &mut newer_stick(), 1 << 22);
}

#[test]
fn an_update_that_clears_writes_nothing_to_a_disk_swapped_in() {
    let found = kept().1;
    let refused = vec![Ok(()), Err(ToolsRefusal::SharesKept)];
    let start = move |disk| updating(&found, disk, refused.clone(), &mut newer_stick());
    every_swap(&start, &|| kept().0, &other, &mut newer_stick(), 1 << 22);
}

#[test]
fn a_volume_no_longer_ready_takes_no_copy() {
    let (mut disk, found) = kept();
    let mut key = [0u8; 512];
    key[..9].copy_from_slice(b"NONOSDK1\x01");
    disk.write_at(KEY_LBA, &key).unwrap();
    let before = disk.written.clone();
    let mut s = newer_stick();
    let mut u = updating(&found, disk, vec![], &mut s);
    assert_eq!(u.step(&mut s, 1 << 22).err(), Some(WriteError::UpdateTargetChanged));
    assert!(!u.sent_any() && u.target_mut().disk.written == before);
}
