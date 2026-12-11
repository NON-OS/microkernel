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

//! A file of a kept drive read through, every chunk checked against the
//! header kept at boot (the reader of nonos_pkg_drive), into its proof digest
//! (nonos_pkg_drive::proof). The walk is bounded by a ceiling on the file
//! size, serves shootdowns between pieces, and refuses rather than panics on
//! a short read, a root or chunk that does not check, or a drive swapped or
//! dropped while it ran (generation.rs).

use alloc::vec::Vec;

use nonos_pkg_drive::proof::{FileProof, PIECE_BYTES};
use nonos_pkg_drive::reader::{Drive, Sectors};
use nonos_pkg_drive::Error;

use super::generation::{generation, still_kept};
use super::rule::{MAX_READ, SECTOR};
use super::{drive, read_drive, HEADERS};

/// What a walk attests of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Walked {
    pub digest: [u8; 32],
    pub serial: u64,
    pub size: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WalkError {
    NoDrive,
    /// No file at that path, or not a regular file.
    NoFile,
    /// The file is larger than the ceiling.
    TooLarge,
    /// A root, the table, a group or a chunk did not check, or a read fell short.
    Unchecked,
    /// The drive was swapped, dropped or kept again while the walk ran.
    Changed,
    NoMemory,
}

struct Kept(u8);

impl Sectors for Kept {
    const MAX_BYTES: usize = MAX_READ as usize;
    fn read(&self, lba: u64, out: &mut [u8]) -> Result<(), Error> {
        read_drive(self.0, lba, out).map_err(|_| Error::Device)
    }
}

/// Walk `path` on the drive of `role`, at most `ceiling` bytes.
pub(crate) fn walk(role: u8, path: &[u8], ceiling: u64) -> Result<Walked, WalkError> {
    let at = generation(role).ok_or(WalkError::NoDrive)?;
    let (_, sectors) = drive(role).ok_or(WalkError::NoDrive)?;
    let header = HEADERS.lock()[usize::from(role) - 1].clone().ok_or(WalkError::NoDrive)?;
    let capacity = sectors.checked_mul(SECTOR).ok_or(WalkError::Unchecked)?;
    let mut d = Drive::from_kept_header(Kept(role), capacity, &header[..], 0)
        .map_err(|_| WalkError::Unchecked)?;
    let span = d.file(path).ok_or(WalkError::NoFile)?;
    if span.size > ceiling {
        return Err(WalkError::TooLarge);
    }
    let mut proof = FileProof::new(path, d.header.serial, span.size);
    let mut piece = Vec::new();
    piece.try_reserve_exact(PIECE_BYTES).map_err(|_| WalkError::NoMemory)?;
    piece.resize(PIECE_BYTES, 0u8);
    let mut off = 0u64;
    while off < span.size {
        let want = (span.size - off).min(PIECE_BYTES as u64) as usize;
        let got = d.read_at(span, off, &mut piece[..want]).map_err(|_| WalkError::Unchecked)?;
        if got != want || !proof.piece(&piece[..want]) {
            return Err(WalkError::Unchecked);
        }
        if generation(role) != Some(at) {
            return Err(WalkError::Changed);
        }
        off += want as u64;
        crate::smp::serve_shootdowns();
    }
    let digest = proof.done().ok_or(WalkError::Unchecked)?;
    if !still_kept(role, at) {
        return Err(WalkError::Changed);
    }
    Ok(Walked { digest, serial: d.header.serial, size: span.size })
}
