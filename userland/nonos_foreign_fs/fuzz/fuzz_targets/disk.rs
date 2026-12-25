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

//! The drive a fuzz input describes: one of the test images with the bytes
//! the input changes laid over it. Writes land in the overlay too, so the
//! image under it never changes and no run pays for a copy of a whole
//! volume.

use std::collections::BTreeMap;

use nonos_foreign_fs::{FsError, Sectors, SectorsMut, SECTOR};

/// An image with changed sectors kept beside it.
pub struct Disk {
    pub base: &'static [u8],
    pub over: BTreeMap<u64, [u8; SECTOR]>,
}

impl Disk {
    pub fn sector(&self, lba: u64) -> [u8; SECTOR] {
        if let Some(s) = self.over.get(&lba) {
            return *s;
        }
        let at = lba as usize * SECTOR;
        let mut s = [0u8; SECTOR];
        s.copy_from_slice(&self.base[at..at + SECTOR]);
        s
    }

    /// Sets the byte at `offset`, wrapped into the image.
    pub fn poke(&mut self, offset: u64, value: u8) {
        let offset = offset % self.base.len() as u64;
        let lba = offset / SECTOR as u64;
        let mut s = self.sector(lba);
        s[(offset % SECTOR as u64) as usize] = value;
        self.over.insert(lba, s);
    }
}

impl Sectors for Disk {
    fn read(&mut self, lba: u64, out: &mut [u8]) -> Result<(), FsError> {
        if lba.saturating_add(out.len().div_ceil(SECTOR) as u64) > self.count() {
            return Err(FsError::Device);
        }
        for (k, chunk) in out.chunks_mut(SECTOR).enumerate() {
            chunk.copy_from_slice(&self.sector(lba + k as u64)[..chunk.len()]);
        }
        Ok(())
    }
    fn count(&self) -> u64 {
        (self.base.len() / SECTOR) as u64
    }
}

impl SectorsMut for Disk {
    fn write(&mut self, lba: u64, data: &[u8]) -> Result<(), FsError> {
        let n = (data.len() / SECTOR) as u64;
        if lba.saturating_add(n) > self.count() || !data.len().is_multiple_of(SECTOR) {
            return Err(FsError::Device);
        }
        for (k, chunk) in data.chunks(SECTOR).enumerate() {
            let mut s = [0u8; SECTOR];
            s.copy_from_slice(chunk);
            self.over.insert(lba + k as u64, s);
        }
        Ok(())
    }
    fn flush(&mut self) -> Result<(), FsError> {
        Ok(())
    }
}
