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

//! One partition served as a sector source of its own: sector 0 is its
//! first, and nothing past its last is read.

use crate::{FsError, Sectors, SECTOR};

pub struct Window<S: Sectors> {
    dev: S,
    first: u64,
    sectors: u64,
}

impl<S: Sectors> Window<S> {
    /// Refused when the extent does not lie on the drive.
    pub fn new(dev: S, first: u64, sectors: u64) -> Result<Window<S>, FsError> {
        match first.checked_add(sectors) {
            Some(end) if end <= dev.count() => Ok(Window { dev, first, sectors }),
            _ => Err(FsError::Corrupt("partition past the end of the drive")),
        }
    }

    pub fn into_inner(self) -> S {
        self.dev
    }
}

impl<S: Sectors> Sectors for Window<S> {
    fn read(&mut self, lba: u64, out: &mut [u8]) -> Result<(), FsError> {
        let count = (out.len() / SECTOR) as u64;
        match lba.checked_add(count) {
            Some(end) if end <= self.sectors => self.dev.read(self.first + lba, out),
            _ => Err(FsError::Corrupt("read past the end of the partition")),
        }
    }

    fn count(&self) -> u64 {
        self.sectors
    }
}
