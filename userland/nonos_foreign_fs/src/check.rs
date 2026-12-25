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

//! A FAT or exFAT volume read through once when a drive is looked at, for
//! damage that a reader passes by but a write would make worse: a folder
//! inside itself, space two entries both claim, a chain that is cut short
//! or runs off the volume. Each directory is read once and each cluster of
//! every chain claimed once, so a loop ends at the first cluster claimed
//! twice, not in a hang. Nothing is written. A volume too large to keep a
//! mark per cluster for, or with more entries than are walked, is left
//! unchecked rather than read without end.

use alloc::vec;
use alloc::vec::Vec;

use crate::FsError;

/// The most clusters marked: 8 Mi, one bit each, 1 MiB.
pub const MOST_CLUSTERS: u32 = 1 << 23;
/// The most entries walked.
pub const MOST_ENTRIES: usize = 1 << 20;

/// What a volume was found to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Health {
    Sound,
    Damaged(Damage),
    /// Too large to be read through here; nothing is known.
    Unchecked,
}

/// What was found wrong, as a person is told it (`Damage::words`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Damage {
    /// A folder holds itself, or one of the folders it is in.
    FolderLoop,
    /// Two entries claim the same space, or a chain comes back on itself.
    Shared,
    /// A chain is cut short, runs off the volume, or the structure named
    /// does not add up.
    Broken(&'static str),
    /// A read of the drive failed partway through.
    Unread,
}

impl Damage {
    pub const fn words(self) -> &'static str {
        match self {
            Damage::FolderLoop => "a folder on it contains itself",
            Damage::Shared => "two of its files use the same space",
            Damage::Broken(_) => "a file or folder on it is cut short",
            Damage::Unread => "part of it could not be read",
        }
    }
}

/// Why a walk stopped.
pub(crate) enum Stop {
    Damaged(Damage),
    TooMuch,
}

impl From<FsError> for Stop {
    fn from(e: FsError) -> Self {
        match e {
            FsError::Corrupt(what) => Stop::Damaged(Damage::Broken(what)),
            FsError::Device => Stop::Damaged(Damage::Unread),
            _ => Stop::Damaged(Damage::Broken("an entry")),
        }
    }
}

impl From<Damage> for Stop {
    fn from(d: Damage) -> Self {
        Stop::Damaged(d)
    }
}

/// A walk's end as the health it found.
pub(crate) fn health(walk: Result<(), Stop>) -> Health {
    match walk {
        Ok(()) => Health::Sound,
        Err(Stop::Damaged(d)) => Health::Damaged(d),
        Err(Stop::TooMuch) => Health::Unchecked,
    }
}

/// One mark per data cluster (2 to `clusters + 1`), and the entries walked.
pub(crate) struct Claims {
    bits: Vec<u64>,
    top: u32,
    entries: usize,
}

impl Claims {
    /// None for a volume with more clusters than are marked.
    pub(crate) fn new(clusters: u32) -> Option<Claims> {
        if clusters > MOST_CLUSTERS {
            return None;
        }
        let top = clusters + 1;
        Some(Claims { bits: vec![0; (top as usize + 64) / 64], top, entries: 0 })
    }

    /// Cluster `n` claimed: refused when out of range or claimed before.
    pub(crate) fn claim(&mut self, n: u32) -> Result<(), Damage> {
        if n < 2 || n > self.top {
            return Err(Damage::Broken("cluster out of range"));
        }
        let (word, bit) = (n as usize / 64, 1u64 << (n % 64));
        if self.bits[word] & bit != 0 {
            return Err(Damage::Shared);
        }
        self.bits[word] |= bit;
        Ok(())
    }

    /// One more entry walked; too many stops the walk.
    pub(crate) fn entry(&mut self) -> Result<(), Stop> {
        self.entries += 1;
        if self.entries > MOST_ENTRIES {
            return Err(Stop::TooMuch);
        }
        Ok(())
    }
}
