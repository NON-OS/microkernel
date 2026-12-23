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

//! An install with a tools partition lays it between the data volume and
//! the ESP, names it in the table in disk order, and zeroes its list and
//! nothing else of it: a list an earlier install left there is gone, and
//! the bytes past the list are left for the copy. A disk too small for the
//! partition is refused before any write.

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/files.rs"]
mod files;
#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/tools_install.rs"]
mod tools_install;

use nonos_disk::{Plan, Region, StoreImage, WriteError, MIN_DISK_SECTORS, TOOLS_SECTORS};
use tools_install::install_with_tools;

const LIST_SECTORS: u64 = 8;

#[test]
fn the_list_is_zeroed_and_the_rest_of_the_partition_left() {
    let f = files::files();
    for total in [MIN_DISK_SECTORS + TOOLS_SECTORS, (1u64 << 32) + (1 << 21)] {
        let image = files::image(&f);
        let tools = install_with_tools(&mut mem_disk::MemDisk::new(total), &image).layout.tools;
        let tools = tools.expect("a tools partition");
        let mut disk = mem_disk::MemDisk::new(total);
        for lba in tools.first..tools.first + 2 * LIST_SECTORS {
            disk.written.insert(lba, [0x4E; 512]);
        }
        let r = install_with_tools(&mut disk, &image);
        assert_eq!(r.layout.tools, Some(tools));
        assert_eq!((r.layout.data.end(), tools.end()), (tools.first, r.layout.esp.first));
        let list = disk.read_sectors(tools.first, LIST_SECTORS as usize);
        assert!(list.iter().all(|&b| b == 0), "the list is zero on {total}");
        let past = disk.read_sectors(tools.first + LIST_SECTORS, LIST_SECTORS as usize);
        assert!(past.iter().all(|&b| b == 0x4E), "the rest is left on {total}");
        let inside = disk.written.range(tools.first..tools.end()).count() as u64;
        assert_eq!(inside, 2 * LIST_SECTORS, "nothing else in the partition on {total}");
        let order: Vec<Region> = r.layout.regions().map(|(region, _)| region).collect();
        assert_eq!(order, Region::ALL);
        assert_ne!(r.partitions[Region::Tools.index()].0, [0; 16]);
    }
}

#[test]
fn a_disk_too_small_for_the_partition_is_refused() {
    let f = files::files();
    let image = files::image(&f);
    let total = MIN_DISK_SECTORS + TOOLS_SECTORS - 1;
    let plan = Plan::with_tools(total, &image, StoreImage::empty(), entropy::ENTROPY);
    let needed_sectors = MIN_DISK_SECTORS + TOOLS_SECTORS;
    let want = WriteError::DiskTooSmall { total_sectors: total, needed_sectors };
    assert_eq!(plan.err(), Some(want));
}
