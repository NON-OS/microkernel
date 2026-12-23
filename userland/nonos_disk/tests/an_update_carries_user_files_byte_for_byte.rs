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

//! What an update carries reaches the new disk byte for byte: setup's
//! answers and the files Linux programs read, at sizes either side of a
//! sector and a page and holding every byte value, read back off the disk
//! by the vfs's own decoding. An update stopped after any step and run again
//! carries the same bytes, since the store it writes is built before the
//! first write and none of it comes from the disk being written.

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/fake_vfs.rs"]
mod fake_vfs;
#[path = "common/files.rs"]
mod files;
#[path = "common/install_target.rs"]
mod install_target;
#[path = "common/install_update.rs"]
mod install_update;
#[path = "common/keep_disk.rs"]
mod keep_disk;
#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/no_stick.rs"]
mod no_stick;
#[path = "common/setup_answers.rs"]
mod setup_answers;
#[path = "common/vfs/mod.rs"]
mod vfs;

/*
 * The vfs files name `alloc`, as a no_std capsule's do.
 */
extern crate alloc;

use std::collections::BTreeMap;

use mem_disk::MemDisk;
use no_stick::NoStick;
use nonos_disk::MIN_DISK_SECTORS;
use nonos_disk::{gather, update, Carried, InstallProgress, Plan, StoreImage};
use nonos_disk_map::STORE_BASE_LBA;
use setup_answers::{answers, vfs_with, ANSWERS};

const SIZES: [usize; 8] = [1, 255, 511, 512, 513, 4095, 4097, 70_001];

/// A running system with answers and a file of each size, each a different
/// run of bytes, the last holding every value from 0 to 255 many times.
fn carried() -> (Carried, BTreeMap<String, Vec<u8>>) {
    let mut v = vfs_with(&answers(-5));
    let mut want = BTreeMap::new();
    for (i, &n) in SIZES.iter().enumerate() {
        let bytes: Vec<u8> = (0..n).map(|j| (j * (2 * i + 1) + i) as u8).collect();
        let path = format!("/linux/guest/files/f{i}.bin");
        v.put(&path, &bytes);
        want.insert(path, bytes);
    }
    want.insert(ANSWERS.to_string(), answers(-5));
    let c = gather(&mut v);
    assert_eq!(c.data, SIZES.len());
    (c, want)
}

/// The carried files as the new disk holds them, setup's marker aside.
fn read_back(disk: &MemDisk, c: &Carried) -> BTreeMap<String, Vec<u8>> {
    let store = disk.read_sectors(STORE_BASE_LBA, c.store.bytes().len() / 512);
    vfs::load(&store).into_iter().filter(|(n, _)| n != "/nonos/setup/done").collect()
}

#[test]
fn an_update_carries_user_files_byte_for_byte() {
    let (c, want) = carried();
    let (mut disk, found) = keep_disk::installed(MIN_DISK_SECTORS, StoreImage::empty(), 2);
    let f = files::files();
    let image = files::image(&f);
    update(&mut disk, &found, &image, c.store.clone(), entropy::ENTROPY, &mut |_| {}).unwrap();
    assert_eq!(read_back(&disk, &c), want);
}

#[test]
fn an_update_stopped_after_any_step_carries_the_same_bytes() {
    let (c, want) = carried();
    let f = files::files();
    let image = files::image(&f);
    let mut stop = 1;
    loop {
        let (disk, found) = keep_disk::installed(MIN_DISK_SECTORS, StoreImage::empty(), 2);
        let plan = Plan::keep(&found, &image, c.store.clone(), entropy::ENTROPY).unwrap();
        let mut session = install_update::updating(plan, disk, &mut NoStick);
        let mut finished = false;
        for _ in 0..stop {
            if let InstallProgress::Done(_) = session.step(&mut NoStick, 1 << 20).unwrap() {
                finished = true;
                break;
            }
        }
        let mut disk = session.into_target().disk;
        update(&mut disk, &found, &image, c.store.clone(), entropy::ENTROPY, &mut |_| {}).unwrap();
        assert_eq!(read_back(&disk, &c), want, "stopped after step {stop}");
        if finished {
            break;
        }
        stop += 1;
    }
    assert!(stop > 4, "the update took {stop} steps");
}
