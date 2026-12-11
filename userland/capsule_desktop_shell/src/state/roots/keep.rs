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

//! The one way the sealed list reaches the disk: written whole under its
//! final name, then persisted. vfs keeps a file as one named record, and a
//! record of the same length is replaced by writing the new bytes where
//! nothing points and repointing the entry in one sector
//! (capsule_vfs blk/store_replace.rs); a first record is appended with
//! sector 0 last (blk/store_write.rs). A sealed list has one length
//! whatever it holds, so the disk holds the old list or the new one, never
//! a mix. No temporary copy is made: vfs has no fsync, and its rename
//! moves only the entry in memory.

use super::files::Files;
use super::seen::Guard;

/// Why a list is not on the disk. The record there is the earlier one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fail {
    /// No bytes, or more than a hand-over carries.
    Bounds,
    /// This boot keeps nothing.
    Amnesic,
    /// The store has not loaded the disk whole, or gave no answer.
    Store,
    /// The store holds something other than what was handed over.
    Stranger,
    Write,
    Persist,
}

/// Write `bytes` and persist them, once `guard` passed. The copy the store
/// loaded at boot is let go first: the store persists only a file its
/// writer made.
pub fn keep(
    files: &mut impl Files,
    guard: &mut Guard,
    bytes: &[u8],
    max: usize,
) -> Result<(), Fail> {
    if bytes.is_empty() || bytes.len() > max {
        return Err(Fail::Bounds);
    }
    if !files.keeping() {
        return Err(Fail::Amnesic);
    }
    guard.pass(files)?;
    files.make_dirs();
    files.unlink();
    if !files.write(bytes) {
        return Err(Fail::Write);
    }
    if !files.persist() {
        return Err(Fail::Persist);
    }
    Ok(())
}
