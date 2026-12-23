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

//! A primary table changed in place made the backup table too, as a writer
//! of the changed table would leave the disk. Mounted beside `crc` and
//! `mem_disk`.

use nonos_disk::BlockSink;

use crate::crc;
use crate::mem_disk::MemDisk;

/// The backup table made the primary again, as a writer of the changed
/// table would leave it.
pub fn mirror(disk: &mut MemDisk) {
    let (array, backup) = (disk.read_sectors(2, 32), disk.sectors - 33);
    let mut h = disk.read_sectors(disk.sectors - 1, 1);
    h[88..92].copy_from_slice(&crc::crc32(&array).to_le_bytes());
    h[16..20].fill(0);
    let own = crc::crc32(&h[..92]);
    h[16..20].copy_from_slice(&own.to_le_bytes());
    disk.write_at(backup, &array).unwrap();
    disk.write_at(disk.sectors - 1, &h).unwrap();
}
