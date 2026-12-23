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

//! The steps of a save, apart from the file service so the host proofs can
//! cut a save off at each of them. The log is written whole beside the last
//! save, under its name with `.part` after it, which the recordings list
//! does not read (recordings.rs keeps names ending `.nevl`); then renamed
//! over the last save, which the file service does in one step, so a reader
//! finds the old log or the new one and never neither; then, on a boot that
//! keeps anything, persisted. A save cut off at any step leaves the last
//! good save as it was: before, the last save was removed first and the new
//! one written after, and a save cut off between the two lost both.

use alloc::vec::Vec;

/// What a save asks of the file service (store.rs answers with the vfs).
pub trait Files {
    fn exists(&mut self, path: &[u8]) -> bool;
    fn make_dir(&mut self, dir: &[u8]) -> Result<(), &'static str>;
    fn unlink(&mut self, path: &[u8]) -> Result<(), &'static str>;
    fn write(&mut self, path: &[u8], data: &[u8]) -> Result<(), &'static str>;
    fn rename(&mut self, from: &[u8], to: &[u8]) -> Result<(), &'static str>;
    fn persist(&mut self, path: &[u8]) -> Result<(), &'static str>;
}

/// Whether a log of `len` bytes is due to be saved, the last save having
/// held `saved_len` bytes at `saved_at`: on the tick when it has grown and
/// `every` has passed; as the window closes (`closing`) whenever it has
/// grown, so closing the City loses nothing of what was played.
pub fn due(
    len: usize,
    saved_len: usize,
    (saved_at, now, every): (u64, u64, u64),
    closing: bool,
) -> bool {
    len != saved_len && (closing || now >= saved_at.saturating_add(every))
}

/// What follows the name of a save being written.
pub const PART: &[u8] = b".part";

/// The name a save of `path` is written under before it takes its place.
pub fn part_of(path: &[u8]) -> Vec<u8> {
    [path, PART].concat()
}

/// Save `log` at `path` under `dir`, persisted when the boot is `keeping`.
pub fn save_steps(
    f: &mut impl Files,
    dir: &[u8],
    path: &[u8],
    log: &[u8],
    keeping: bool,
) -> Result<(), &'static str> {
    f.make_dir(dir).or_else(|e| if f.exists(dir) { Ok(()) } else { Err(e) })?;
    let part = part_of(path);
    // A part a save cut off left behind is written again as this process.
    if f.exists(&part) {
        f.unlink(&part)?;
    }
    f.write(&part, log)?;
    f.rename(&part, path)?;
    if keeping {
        f.persist(path)?;
    }
    Ok(())
}
