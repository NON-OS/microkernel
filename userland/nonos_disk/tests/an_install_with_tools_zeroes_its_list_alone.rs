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
//! the ESP, names it in the table in disk order, and before the copy has
//! zeroed its list and nothing else of it: a list an earlier install left
//! there is gone, and the bytes past the list are left for the copy. Until
//! the copy has landed no store header and no disk plan is on the disk, so
//! no kernel takes a disk the copy stopped on. A disk too small for the
//! partition is refused before any write.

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
#[path = "common/tools_install.rs"]
mod tools_install;
#[path = "common/tools_started.rs"]
mod tools_started;
#[path = "common/tools_stick.rs"]
mod tools_stick;

use install_target::target;
use mem_disk::MemDisk;
use nonos_disk::{plan_install, Install, InstallProgress, Plan, Region, StoreImage, WriteError};
use nonos_disk::{MIN_DISK_SECTORS, TOOLS_SECTORS};
use nonos_disk_map::{PLAN_LBA, STORE_BASE_LBA};

const LIST_SECTORS: u64 = 8;

fn no_magic(disk: &MemDisk) -> bool {
    let (store, plan) = (disk.read_sectors(STORE_BASE_LBA, 1), disk.read_sectors(PLAN_LBA, 1));
    &store[..8] != b"NONOSTR1" && &plan[..8] != b"NONOSDP1"
}

#[test]
fn the_list_is_zeroed_and_the_rest_of_the_partition_left() {
    let f = files::files();
    for total in [MIN_DISK_SECTORS + TOOLS_SECTORS, (1u64 << 32) + (1 << 21)] {
        let image = files::image(&f);
        let mut disk = MemDisk::new(total);
        let tools = tools_install::install_with_tools(&mut disk, &image).layout.tools;
        let tools = tools.expect("a tools partition");
        for lba in tools.first..tools.first + 2 * LIST_SECTORS {
            disk.written.insert(lba, [0x4E; 512]);
        }
        let mut stick = tools_stick::stick();
        let mut t = target(disk);
        let e = entropy::ENTROPY;
        let planned = plan_install(&image, StoreImage::empty(), e, &mut t, &mut stick).unwrap();
        let mut install = Install::new(planned, t).unwrap();
        while !matches!(install.step(&mut stick, 1 << 22).unwrap(), InstallProgress::Copying { .. })
        {
        }
        let disk = &install.target_mut().disk;
        let list = disk.read_sectors(tools.first, LIST_SECTORS as usize);
        assert!(list.iter().all(|&b| b == 0), "the list is zero on {total}");
        let past = disk.read_sectors(tools.first + LIST_SECTORS, LIST_SECTORS as usize);
        assert!(past.iter().all(|&b| b == 0x4E), "the rest is left on {total}");
        assert!(no_magic(disk), "no store and no plan before the copy on {total}");
        loop {
            let step = install.step(&mut stick, 1 << 22).unwrap();
            assert!(no_magic(&install.target_mut().disk), "no store while copying on {total}");
            if matches!(step, InstallProgress::ToolsLanded) {
                break;
            }
        }
        let r = install_run::run(&mut install, &mut stick).unwrap();
        assert_eq!(r.layout.tools, Some(tools));
        assert_eq!((r.layout.data.end(), tools.end()), (tools.first, r.layout.esp.first));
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
