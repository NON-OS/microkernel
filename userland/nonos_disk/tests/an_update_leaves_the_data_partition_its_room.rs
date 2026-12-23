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

//! A tools partition never takes the data partition below its smallest
//! size: one put into the table of the smallest disk, cut from the end of
//! its data partition, makes the disk one an update refuses as moved.

#[path = "common/gpt_sweep/crc.rs"]
mod crc;
#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/files.rs"]
mod files;
#[path = "common/keep_disk.rs"]
mod keep_disk;
#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/table_edit.rs"]
mod table_edit;
#[path = "common/table_mirror.rs"]
mod table_mirror;

use nonos_disk::Keep::{No, Ready};
use nonos_disk::{read_installed, Guid, NotKept, StoreImage, MIN_DISK_SECTORS};
use table_edit::{edit, shift};

const MIB: i64 = 2048;

#[test]
fn a_tools_partition_cut_from_the_smallest_data_partition_is_refused() {
    let (mut disk, found) = keep_disk::installed(MIN_DISK_SECTORS, StoreImage::empty(), 2);
    assert_eq!(read_installed(&mut disk), Ready(found));
    let data = found.layout.data;
    edit(&mut disk, |_, a| {
        a.copy_within(3 * 128..4 * 128, 4 * 128);
        let tools = &mut a[3 * 128..4 * 128];
        tools.fill(0);
        tools[..16].copy_from_slice(&Guid::NONOS_TOOLS.0);
        tools[16..32].copy_from_slice(&[0x33; 16]);
        tools[32..40].copy_from_slice(&(data.end() - MIB as u64).to_le_bytes());
        tools[40..48].copy_from_slice(&(data.end() - 1).to_le_bytes());
        tools[48] = 1 << 1;
        for (j, unit) in "NONOS-TOOLS".encode_utf16().enumerate() {
            tools[56 + 2 * j..58 + 2 * j].copy_from_slice(&unit.to_le_bytes());
        }
        shift(a, 2 * 128 + 40, -MIB);
    });
    table_mirror::mirror(&mut disk);
    assert_eq!(read_installed(&mut disk), No(NotKept::Moved));
}
