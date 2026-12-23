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

//! Writing a backup so the power going off at any step leaves either the
//! last good backup or the new one, never a part of one: the new file is
//! written beside the old one and kept, read back, opened once by the
//! keyring, and only then named over the old one and kept again.

use alloc::vec::Vec;

/// Where the backup is kept, and the name it is written under first.
pub const PATH: &[u8] = b"/data/wallet-backup.nbak";
pub const PART: &[u8] = b"/data/wallet-backup.nbak.part";

/// The file store, as the wallet reaches it. `keep` makes a written file
/// outlive the power; `rename` replaces `to` in one step.
pub trait Disk {
    fn write(&mut self, path: &[u8], data: &[u8]) -> bool;
    fn keep(&mut self, path: &[u8]) -> bool;
    fn read(&mut self, path: &[u8]) -> Option<Vec<u8>>;
    fn rename(&mut self, from: &[u8], to: &[u8]) -> bool;
}

/// The step a save stopped at, for what the person is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stopped {
    Write,
    Keep,
    ReadBack,
    Rename,
}

impl Stopped {
    pub fn said(self) -> &'static str {
        match self {
            Stopped::Write | Stopped::Keep => {
                "The backup could not be written to this computer's disk. Nothing was saved."
            }
            Stopped::ReadBack => {
                "The backup read back differently from what was written. Nothing was saved."
            }
            Stopped::Rename => {
                "The backup was written but could not take the place of the old one."
            }
        }
    }
}

/// The first half: `file` written under `PART` and kept, then read back.
/// The keyring is to open what was read before `finish` is called.
pub fn stage(disk: &mut dyn Disk, file: &[u8]) -> Result<Vec<u8>, Stopped> {
    if !disk.write(PART, file) {
        return Err(Stopped::Write);
    }
    if !disk.keep(PART) {
        return Err(Stopped::Keep);
    }
    match disk.read(PART) {
        Some(back) if back == file => Ok(back),
        _ => Err(Stopped::ReadBack),
    }
}

/// The second half, once the keyring opened the file read back: named over
/// the old backup and kept. Until then the old backup is what is kept.
pub fn finish(disk: &mut dyn Disk) -> Result<(), Stopped> {
    if !disk.rename(PART, PATH) {
        return Err(Stopped::Rename);
    }
    if !disk.keep(PATH) {
        return Err(Stopped::Keep);
    }
    Ok(())
}
