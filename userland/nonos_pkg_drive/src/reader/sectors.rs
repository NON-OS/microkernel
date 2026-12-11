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

//! What a reader needs of the device: whole sectors from an LBA, at most
//! MAX_BYTES a call, such as the drive read of the kernel.

use crate::error::Error;

pub const SECTOR: u64 = 512;

pub trait Sectors {
    /// The most bytes one read may ask for: a whole number of sectors.
    const MAX_BYTES: usize;
    /// `out.len()` bytes, a whole number of sectors, from sector `lba`.
    fn read(&self, lba: u64, out: &mut [u8]) -> Result<(), Error>;
}

/// `out.len()` bytes from byte `at` of the drive, `at` a whole sector, in
/// as many reads as MAX_BYTES takes. The tail past the last whole sector is
/// read through a sector of scratch.
pub fn read_bytes<S: Sectors>(dev: &S, at: u64, out: &mut [u8]) -> Result<(), Error> {
    if !at.is_multiple_of(SECTOR) {
        return Err(Error::Geometry);
    }
    let step = S::MAX_BYTES - S::MAX_BYTES % SECTOR as usize;
    let whole = out.len() - out.len() % SECTOR as usize;
    let mut lba = at / SECTOR;
    for piece in out[..whole].chunks_mut(step) {
        dev.read(lba, piece)?;
        lba += piece.len() as u64 / SECTOR;
    }
    let tail = &mut out[whole..];
    if !tail.is_empty() {
        let mut s = [0u8; SECTOR as usize];
        dev.read(lba, &mut s)?;
        tail.copy_from_slice(&s[..tail.len()]);
    }
    Ok(())
}
