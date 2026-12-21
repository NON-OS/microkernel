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

//! A removal the device stops at any write leaves a disk that a removal run
//! again finishes, to the very bytes of one never stopped: the primary
//! table goes last, so until then the disk still reads as the installer's.
//! Stopped at the flush, every write is in, so the disk is already the
//! bytes of a finished removal and a second one finds nothing to remove.

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/files.rs"]
mod files;
#[path = "common/mem_disk.rs"]
mod mem_disk;

use mem_disk::MemDisk;
use nonos_disk::MIN_DISK_SECTORS;
use nonos_disk::{install, removal, remove, BlockSink, RemoveError, SinkError, StoreImage};

/// A disk that takes `left` writes, then refuses every write and flush.
struct Stops {
    disk: MemDisk,
    left: usize,
}

impl BlockSink for Stops {
    fn capacity_sectors(&mut self) -> Result<u64, SinkError> {
        self.disk.capacity_sectors()
    }
    fn write_at(&mut self, lba: u64, data: &[u8]) -> Result<(), SinkError> {
        self.left = self.left.checked_sub(1).ok_or(SinkError(-5))?;
        self.disk.write_at(lba, data)
    }
    fn read_at(&mut self, lba: u64, out: &mut [u8]) -> Result<(), SinkError> {
        self.disk.read_at(lba, out)
    }
    fn flush(&mut self) -> Result<(), SinkError> {
        if self.left == 0 {
            return Err(SinkError(-5));
        }
        self.disk.flush()
    }
}

#[test]
fn a_removal_stopped_anywhere_can_be_run_again() {
    let f = files::files();
    let mut fresh = MemDisk::new(MIN_DISK_SECTORS);
    install(&mut fresh, &files::image(&f), StoreImage::empty(), entropy::ENTROPY, &mut |_| {})
        .unwrap();
    let runs = removal(&mut fresh).unwrap().runs.len();
    let mut whole = MemDisk { sectors: fresh.sectors, written: fresh.written.clone() };
    remove(&mut whole).unwrap();
    for left in 0..=runs {
        let disk = MemDisk { sectors: fresh.sectors, written: fresh.written.clone() };
        let mut stops = Stops { disk, left };
        assert_eq!(remove(&mut stops), Err(RemoveError::Sink(SinkError(-5))), "after {left}");
        let mut disk = stops.disk;
        if left == runs {
            assert_eq!(remove(&mut disk), Err(RemoveError::NotNonos));
        } else {
            remove(&mut disk).unwrap_or_else(|e| panic!("run again after {left} writes: {e}"));
        }
        assert!(disk.written == whole.written, "after {left} writes: not the bytes of one");
    }
}
