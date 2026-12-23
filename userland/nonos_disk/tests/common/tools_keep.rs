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

//! An installed disk with a tools partition as an update finds one.
//! Mounted beside `entropy`, `files`, `mem_disk` and `tools_install`.

use crate::mem_disk::MemDisk;
use crate::{files, tools_install};
use nonos_disk::{BlockSink, Installed};
use nonos_disk_map::KEY_LBA;

/// A disk of `total` sectors installed with tools, with the key header a
/// first boot leaves, and what `read_installed` should find on it.
pub fn tools_disk(total: u64) -> (MemDisk, Installed) {
    let f = files::files();
    let mut disk = MemDisk::new(total);
    let r = tools_install::install_with_tools(&mut disk, &files::image(&f));
    let mut key = [0u8; 512];
    key[..9].copy_from_slice(b"NONOSDK1\x02");
    disk.write_at(KEY_LBA, &key).unwrap();
    (disk, Installed { layout: r.layout, disk: r.disk_guid, partitions: r.partitions })
}
