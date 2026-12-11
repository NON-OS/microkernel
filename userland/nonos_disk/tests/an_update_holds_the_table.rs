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

//! An update writes no partition table, so it goes only where the table is
//! as this writer wrote it: one with either checksum off, a header field
//! changed, a fifth entry, or an entry retyped, renamed or flagged, its
//! checksums made good again, is refused, and the table put back is not.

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

use nonos_disk::Keep::{No, Ready};
use nonos_disk::{read_installed, BlockSink, NotKept, SinkError, StoreImage, MIN_DISK_SECTORS};
use table_edit::{edit, shift};

#[test]
fn a_table_this_writer_did_not_write_is_refused() {
    let (mut disk, found) = keep_disk::installed(MIN_DISK_SECTORS, StoreImage::empty(), 2);
    let head = disk.read_sectors(0, 34);
    /* Each header field one up: signature, sizes, LBAs, count, entry size. */
    let header = [0usize, 12, 24, 32, 40, 48, 72, 80, 84].map(|at| (true, at));
    /* The type of a fifth entry, the type of the store, the name of the data, the flags of the ESP. */
    let array = [4 * 128, 0, 2 * 128 + 56, 3 * 128 + 48].map(|at| (false, at));
    for (in_header, at) in header.into_iter().chain(array) {
        edit(&mut disk, |h, a| if in_header { shift(h, at, 1) } else { a[at] ^= 1 });
        assert_eq!(read_installed(&mut disk), No(NotKept::Table), "{in_header} {at}");
        disk.write_at(0, &head).unwrap();
    }
    /* The checksum of the header off; then the array, an unused name. */
    let unused = 100 * 128 + 56;
    for (lba, at) in [(1u64, 16usize), (2 + unused as u64 / 512, unused % 512)] {
        let mut s = disk.read_sectors(lba, 1);
        s[at] ^= 1;
        disk.write_at(lba, &s).unwrap();
        assert_eq!(read_installed(&mut disk), No(NotKept::Table), "checksum, sector {lba}");
        disk.write_at(0, &head).unwrap();
    }
    disk.write_at(0, &head).unwrap();
    assert_eq!(read_installed(&mut disk), Ready(found));
}

#[test]
fn an_update_refuses_a_bad_or_divergent_backup_table() {
    let (mut disk, found) = keep_disk::installed(MIN_DISK_SECTORS, StoreImage::empty(), 2);
    let at = found.layout.backup_header_lba;
    let header = disk.read_sectors(at, 1);
    let mut bad = header.clone();
    bad[16] ^= 1;
    disk.write_at(at, &bad).unwrap();
    assert_eq!(read_installed(&mut disk), No(NotKept::Table));

    let array_at = found.layout.backup_array_lba;
    let array = disk.read_sectors(array_at, 32);
    let mut other = array.clone();
    other[16] ^= 1;
    let mut other_header = header.clone();
    other_header[88..92].copy_from_slice(&crc::crc32(&other).to_le_bytes());
    other_header[16..20].fill(0);
    let checksum = crc::crc32(&other_header[..92]);
    other_header[16..20].copy_from_slice(&checksum.to_le_bytes());
    disk.write_at(array_at, &other).unwrap();
    disk.write_at(at, &other_header).unwrap();
    assert_eq!(read_installed(&mut disk), No(NotKept::Table));

    disk.write_at(array_at, &array).unwrap();
    disk.write_at(at, &header).unwrap();
    assert_eq!(read_installed(&mut disk), Ready(found));
}

#[test]
fn an_update_refuses_an_unreadable_backup_table() {
    struct ReadBeforeBackup(mem_disk::MemDisk, u64);
    impl BlockSink for ReadBeforeBackup {
        fn capacity_sectors(&mut self) -> Result<u64, SinkError> {
            self.0.capacity_sectors()
        }

        fn read_at(&mut self, lba: u64, out: &mut [u8]) -> Result<(), SinkError> {
            if lba >= self.1 {
                return Err(SinkError(-5));
            }
            self.0.read_at(lba, out)
        }

        fn write_at(&mut self, _: u64, _: &[u8]) -> Result<(), SinkError> {
            Err(SinkError(-5))
        }

        fn flush(&mut self) -> Result<(), SinkError> {
            Err(SinkError(-5))
        }
    }

    let (disk, found) = keep_disk::installed(MIN_DISK_SECTORS, StoreImage::empty(), 2);
    let mut disk = ReadBeforeBackup(disk, found.layout.backup_array_lba);
    assert_eq!(read_installed(&mut disk), No(NotKept::Unread));
}
