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

//! A disk for the fuzz targets that holds only the sectors written to it,
//! and holds every caller to the `BlockSink` contract: a read is whole
//! sectors and ends inside the size the disk reports, and inside the
//! window a target allows, or the target fails.

use std::collections::BTreeMap;
use std::ops::Range;

use nonos_disk::{BlockSink, SinkError, SECTOR_SIZE};

#[derive(Clone)]
pub struct Sparse {
    pub total: u64,
    pub sectors: BTreeMap<u64, [u8; SECTOR_SIZE]>,
    /// The sectors a read may touch.
    pub window: Range<u64>,
}

impl Sparse {
    pub fn new(total: u64) -> Sparse {
        Sparse { total, sectors: BTreeMap::new(), window: 0..u64::MAX }
    }

    /// Byte `edit[2]` at, and `edit[3]` xored after, the place `edit[0..2]`
    /// names among the bytes of `lbas`.
    pub fn damage(&mut self, lbas: &[u64], edit: &[u8]) {
        let at = u16::from_le_bytes([edit[0], edit[1]]) as usize % (lbas.len() * SECTOR_SIZE);
        let sector = self.sectors.entry(lbas[at / SECTOR_SIZE]).or_insert([0; SECTOR_SIZE]);
        sector[at % SECTOR_SIZE] = edit[2];
        sector[(at + 1) % SECTOR_SIZE] ^= edit[3];
    }
}

impl BlockSink for Sparse {
    fn capacity_sectors(&mut self) -> Result<u64, SinkError> {
        Ok(self.total)
    }
    fn write_at(&mut self, lba: u64, data: &[u8]) -> Result<(), SinkError> {
        for (i, s) in data.chunks_exact(SECTOR_SIZE).enumerate() {
            self.sectors.insert(lba + i as u64, s.try_into().unwrap());
        }
        Ok(())
    }
    fn read_at(&mut self, lba: u64, out: &mut [u8]) -> Result<(), SinkError> {
        let n = (out.len() / SECTOR_SIZE) as u64;
        assert!(!out.is_empty() && out.len() % SECTOR_SIZE == 0, "a read of part of a sector");
        assert!(lba.checked_add(n).is_some_and(|e| e <= self.total), "a read past the disk");
        assert!(
            self.window.start <= lba && lba + n <= self.window.end,
            "a read outside {:?}",
            self.window
        );
        for (i, s) in out.chunks_exact_mut(SECTOR_SIZE).enumerate() {
            s.copy_from_slice(self.sectors.get(&(lba + i as u64)).unwrap_or(&[0; SECTOR_SIZE]));
        }
        Ok(())
    }
    fn flush(&mut self) -> Result<(), SinkError> {
        Ok(())
    }
}
