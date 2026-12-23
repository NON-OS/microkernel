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

//! The witness apart from an install: what it holds after each write,
//! and the writes it refuses.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use super::print::fingerprint;
use super::watched::Watched;
use super::witness::Witness;
use crate::sink::{BlockSink, SinkError, SECTOR_SIZE};

const TOTAL: u64 = 1 << 20;

#[derive(Default)]
struct Disk {
    sectors: BTreeMap<u64, Vec<u8>>,
    unreadable: bool,
}

impl BlockSink for Disk {
    fn capacity_sectors(&mut self) -> Result<u64, SinkError> {
        Ok(TOTAL)
    }
    fn write_at(&mut self, lba: u64, data: &[u8]) -> Result<(), SinkError> {
        for (i, s) in (0u64..).zip(data.chunks(SECTOR_SIZE)) {
            self.sectors.insert(lba + i, s.to_vec());
        }
        Ok(())
    }
    fn read_at(&mut self, lba: u64, out: &mut [u8]) -> Result<(), SinkError> {
        if self.unreadable {
            return Err(SinkError(-5));
        }
        for (i, s) in (0u64..).zip(out.chunks_mut(SECTOR_SIZE)) {
            s.fill(0);
            if let Some(b) = self.sectors.get(&(lba + i)) {
                s.copy_from_slice(b);
            }
        }
        Ok(())
    }
    fn flush(&mut self) -> Result<(), SinkError> {
        Ok(())
    }
}

const MARKER: [u8; SECTOR_SIZE] = [1; SECTOR_SIZE];
const BACKUP: [u8; SECTOR_SIZE] = [2; SECTOR_SIZE];

fn witness(disk: &mut Disk) -> Witness {
    let mut w = Witness::new(fingerprint(disk, TOTAL).expect("a print"), TOTAL);
    w.candidates = alloc::vec![(0, MARKER), (TOTAL - 1, BACKUP)];
    w
}

fn write(disk: &mut Disk, w: &mut Witness, lba: u64, bytes: &[u8]) -> Result<(), SinkError> {
    Watched { sink: disk, witness: w }.write_at(lba, bytes)
}

#[test]
fn the_marker_then_the_backup_header_carry_the_check() {
    let mut disk = Disk::default();
    let mut w = witness(&mut disk);
    write(&mut disk, &mut w, 0, &MARKER).expect("the marker");
    write(&mut disk, &mut w, 5, &[0; SECTOR_SIZE]).expect("checked by the marker");
    write(&mut disk, &mut w, TOTAL - 1, &BACKUP).expect("the backup header");
    write(&mut disk, &mut w, 0, &[3; SECTOR_SIZE]).expect("the MBR over the marker");
    write(&mut disk, &mut w, 1, &[4; SECTOR_SIZE]).expect("checked by the backup header");
    assert_eq!(w.written, 5 * SECTOR_SIZE as u64);
    disk.sectors.insert(TOTAL - 1, alloc::vec![9; SECTOR_SIZE]);
    assert!(write(&mut disk, &mut w, 2, &[5; SECTOR_SIZE]).is_err(), "a changed backup header");
    assert!(!disk.sectors.contains_key(&2));
}

#[test]
fn a_write_that_would_cover_every_sector_held_is_refused() {
    let mut disk = Disk::default();
    let mut w = witness(&mut disk);
    write(&mut disk, &mut w, 0, &MARKER).expect("the marker");
    assert!(write(&mut disk, &mut w, 0, &[3; SECTOR_SIZE]).is_err());
    assert_eq!(disk.sectors.get(&0).map(Vec::as_slice), Some(&MARKER[..]));
    assert!(w.changed);
    assert!(write(&mut disk, &mut w, 7, &[0; SECTOR_SIZE]).is_err(), "for good");
}

#[test]
fn before_the_marker_the_print_carries_the_check() {
    let mut disk = Disk::default();
    let mut w = witness(&mut disk);
    disk.sectors.insert(40, alloc::vec![8; SECTOR_SIZE]);
    assert!(write(&mut disk, &mut w, 0, &MARKER).is_err(), "a superblock appeared");
    let mut disk = Disk::default();
    let mut w = witness(&mut disk);
    disk.unreadable = true;
    assert!(write(&mut disk, &mut w, 0, &MARKER).is_err(), "a disk that does not answer");
    assert!(disk.sectors.is_empty());
}
