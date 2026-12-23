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

//! The kernel finds the tools partition by the type the installer writes
//! it with, where the layout put it, and the store, plan and data where
//! they were, the data partition ending where the tools partition starts.
//! On a disk installed without one it finds none.

use crate::kernel_gpt::tools::{tools, NONOS_TOOLS};
use crate::kernel_gpt::{entries, header, places, Entry, Extent, Places, Which};
use crate::mem_disk::MemDisk;
use crate::tools_install::install_with_tools;
use crate::{files, written::written};
use nonos_disk::{Guid, MIN_DISK_SECTORS, TOOLS_SECTORS};

fn read(disk: &MemDisk, total: u64) -> Vec<Entry> {
    let h = header::parse_as(&disk.read_sectors(1, 1), total, Which::Primary).expect("a header");
    let array = disk.read_sectors(h.entries_lba, h.array_sectors() as usize);
    entries(&h, &array).expect("the entries")
}

fn ext(x: nonos_disk::Extent) -> Extent {
    Extent { first: x.first, sectors: x.sectors }
}

#[test]
fn the_kernels_tools_type_is_the_one_written() {
    assert_eq!(NONOS_TOOLS, Guid::NONOS_TOOLS.0);
}

#[test]
fn the_kernel_finds_the_tools_partition_where_the_layout_put_it() {
    let f = files::files();
    for total in [MIN_DISK_SECTORS + TOOLS_SECTORS, (1u64 << 33) + (1 << 21) + 5] {
        let mut disk = MemDisk::new(total);
        let l = install_with_tools(&mut disk, &files::image(&f)).layout;
        let t = l.tools.expect("a tools partition");
        let e = read(&disk, total);
        assert_eq!(tools(&e), Some(ext(t)), "{total}");
        let want = Places { store: ext(l.store), plan: ext(l.plan), data: Some(ext(l.data)) };
        assert_eq!(places(&e), Some(want), "{total}");
        assert_eq!(want.data.map(|d| d.end()), Some(t.first), "data ends at the tools");
    }
}

#[test]
fn the_kernel_finds_none_on_a_disk_installed_without() {
    let (disk, _, _) = written(MIN_DISK_SECTORS);
    assert_eq!(tools(&read(&disk, MIN_DISK_SECTORS)), None);
}
