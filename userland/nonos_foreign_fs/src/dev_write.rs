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

//! A sector source that can also be written, and byte writes over it. A
//! write that does not cover whole sectors reads the sectors it touches
//! first, so the bytes around it stay as they were.

use crate::{FsError, Sectors, SECTOR};

pub trait SectorsMut: Sectors {
    /// Writes whole sectors from `lba`; `data` is a multiple of 512 bytes.
    fn write(&mut self, lba: u64, data: &[u8]) -> Result<(), FsError>;
    /// Asks the drive to put what it cached on the medium.
    fn flush(&mut self) -> Result<(), FsError>;
}

impl<S: SectorsMut + ?Sized> SectorsMut for &mut S {
    fn write(&mut self, lba: u64, data: &[u8]) -> Result<(), FsError> {
        (**self).write(lba, data)
    }

    fn flush(&mut self) -> Result<(), FsError> {
        (**self).flush()
    }
}

/// Writes `data` at byte `offset`, which need not be aligned. Nothing is
/// written past the end of the source.
pub fn write_at<S: SectorsMut>(dev: &mut S, offset: u64, data: &[u8]) -> Result<(), FsError> {
    let end = offset.checked_add(data.len() as u64).ok_or(FsError::Corrupt("offset"))?;
    if end > dev.count().saturating_mul(SECTOR as u64) {
        return Err(FsError::Corrupt("past the end of the drive"));
    }
    let mut done = 0;
    while done < data.len() {
        let at = offset + done as u64;
        let (lba, skip) = (at / SECTOR as u64, (at % SECTOR as u64) as usize);
        let left = data.len() - done;
        if skip == 0 && left >= SECTOR {
            let whole = left - left % SECTOR;
            dev.write(lba, &data[done..done + whole])?;
            done += whole;
            continue;
        }
        let mut sector = [0u8; SECTOR];
        dev.read(lba, &mut sector)?;
        let n = (SECTOR - skip).min(left);
        sector[skip..skip + n].copy_from_slice(&data[done..done + n]);
        dev.write(lba, &sector)?;
        done += n;
    }
    Ok(())
}
