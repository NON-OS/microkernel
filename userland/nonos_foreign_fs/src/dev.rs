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

//! The sector source a volume is read through, and byte reads over it.
//! Drives are addressed in 512-byte sectors, as the kernel block layer
//! serves them; a volume whose own sector is larger reads several.

use crate::FsError;

pub const SECTOR: usize = 512;

pub trait Sectors {
    /// Reads whole sectors from `lba` into `out`, a multiple of 512 bytes.
    fn read(&mut self, lba: u64, out: &mut [u8]) -> Result<(), FsError>;
    /// The sectors the source holds.
    fn count(&self) -> u64;
}

/// A source lent rather than given, so a caller keeps its device after the
/// volume is done with it.
impl<S: Sectors + ?Sized> Sectors for &mut S {
    fn read(&mut self, lba: u64, out: &mut [u8]) -> Result<(), FsError> {
        (**self).read(lba, out)
    }

    fn count(&self) -> u64 {
        (**self).count()
    }
}

/// Reads `out.len()` bytes from byte `offset`, which need not be aligned.
/// A read past the end of the source is refused before any sector is asked.
pub fn read_at<S: Sectors>(dev: &mut S, offset: u64, out: &mut [u8]) -> Result<(), FsError> {
    let end = offset.checked_add(out.len() as u64).ok_or(FsError::Corrupt("offset"))?;
    if end > dev.count().saturating_mul(SECTOR as u64) {
        return Err(FsError::Corrupt("past the end of the drive"));
    }
    let mut sector = [0u8; SECTOR];
    let mut done = 0;
    while done < out.len() {
        let at = offset + done as u64;
        let lba = at / SECTOR as u64;
        let skip = (at % SECTOR as u64) as usize;
        let left = out.len() - done;
        if skip == 0 && left >= SECTOR {
            let whole = left - left % SECTOR;
            dev.read(lba, &mut out[done..done + whole])?;
            done += whole;
            continue;
        }
        dev.read(lba, &mut sector)?;
        let n = (SECTOR - skip).min(left);
        out[done..done + n].copy_from_slice(&sector[skip..skip + n]);
        done += n;
    }
    Ok(())
}

/// Bytes from one sector kept in `cache`, read again only when `offset`
/// moves to another sector: a cluster chain walks the same table sector
/// entry after entry.
pub(crate) fn cached_bytes<S: Sectors>(
    dev: &mut S,
    cache: &mut Option<(u64, [u8; SECTOR])>,
    offset: u64,
    out: &mut [u8],
) -> Result<(), FsError> {
    for (i, b) in out.iter_mut().enumerate() {
        let at = offset + i as u64;
        let lba = at / SECTOR as u64;
        let sector = match cache {
            Some((l, s)) if *l == lba => s,
            _ => {
                let mut s = [0u8; SECTOR];
                read_at(dev, lba * SECTOR as u64, &mut s)?;
                &mut cache.insert((lba, s)).1
            }
        };
        *b = sector[(at % SECTOR as u64) as usize];
    }
    Ok(())
}
