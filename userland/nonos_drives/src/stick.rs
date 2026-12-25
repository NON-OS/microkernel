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

//! The kernel's calls for the plugged-in stick, as the drive service makes
//! them: its size and generation, whole sectors read and written, and a
//! flush. Each can be refused because this service was granted no right
//! to it; the service then says so rather than fail quietly.

use nonos_foreign_fs::{FsError, Sectors, SectorsMut, SECTOR};

/// The bytes of one sector the kernel serves.
pub const SECTOR_BYTES: u64 = SECTOR as u64;

/// What the kernel serves now: the sectors, and a generation that moves
/// whenever what it serves may be another medium.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stat {
    pub sectors: u64,
    pub generation: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StickError {
    /// The kernel grants this service no right to the call.
    NoRight,
    /// The generation named is no longer the one served: the stick was
    /// pulled or another put in its place.
    Swapped,
    /// The stick did not answer, or answered in error.
    Device,
}

pub trait Stick {
    /// What is served, or None with no stick in.
    fn stat(&mut self) -> Result<Option<Stat>, StickError>;
    /// Whole sectors from `lba` into `out`.
    fn read(&mut self, lba: u64, out: &mut [u8]) -> Result<(), StickError>;
    /// Whole sectors at `lba`, refused unless `generation` is still served.
    fn write(&mut self, generation: u32, lba: u64, data: &[u8]) -> Result<(), StickError>;
    /// What the stick holds in its own cache, put down on its medium.
    fn flush(&mut self) -> Result<(), StickError>;
}

/// The stick as a sector source for `nonos_foreign_fs`, of the size `stat`
/// gave. It writes only under a `generation` (`Watch::writable`), and a
/// write the kernel refuses as swapped fails the whole operation.
pub struct Source<'a, S: Stick> {
    pub stick: &'a mut S,
    pub sectors: u64,
    pub generation: Option<u32>,
}

impl<S: Stick> Sectors for Source<'_, S> {
    fn read(&mut self, lba: u64, out: &mut [u8]) -> Result<(), FsError> {
        let end = lba.checked_add((out.len() / SECTOR) as u64).ok_or(FsError::Device)?;
        if end > self.sectors {
            return Err(FsError::Device);
        }
        self.stick.read(lba, out).map_err(|_| FsError::Device)
    }

    fn count(&self) -> u64 {
        self.sectors
    }
}

impl<S: Stick> SectorsMut for Source<'_, S> {
    fn write(&mut self, lba: u64, data: &[u8]) -> Result<(), FsError> {
        let generation = self.generation.ok_or(FsError::Device)?;
        let end = lba.checked_add((data.len() / SECTOR) as u64).ok_or(FsError::Device)?;
        if end > self.sectors {
            return Err(FsError::Device);
        }
        self.stick.write(generation, lba, data).map_err(|_| FsError::Device)
    }

    fn flush(&mut self) -> Result<(), FsError> {
        self.stick.flush().map_err(|_| FsError::Device)
    }
}
