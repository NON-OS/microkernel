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

//! What Files says when a disk takes no write: the store answers ENOSPC
//! when it has no room, which the vfs client words "no space left", and
//! EROFS for a disk served read only, "read-only". Every place that writes
//! (a new file or folder, a rename, a delete, a paste, a duplicate, the
//! permissions, an undo, the tags and preferences) says which, plainly,
//! and the drive card shows the space. A drive pulled out (ENODEV, "drive
//! removed") is said as such too.

use nonos_app_skeleton::clients::vfs::{BUSY, NO_SPACE, READ_ONLY};

use super::disk::Said;

/// What the vfs client says for ENODEV: the drive was pulled out.
pub const DRIVE_REMOVED: &str = "drive removed";
/// Anything asked of a drive that was pulled out.
pub const GONE: &[u8] = b"The drive was removed: nothing on it can be used until it is back";
/// Some of several asked of a drive that was pulled out.
pub const SOME_GONE: &[u8] = b"Some items could not be done: their drive was removed";
/// A write that did not fit: on the disk, or in memory on a start that keeps
/// nothing, where the store answers full the same way (capsule_vfs budget).
pub const FULL: &[u8] = b"No room left where it goes: delete files to make room";
/// A write to a disk served read only.
pub const CAN_ONLY_READ: &[u8] = b"This disk can only be read";
/// Some of several writes did not fit.
pub const SOME_FULL: &[u8] =
    b"Some items could not be done: no room left where they go; delete files to make room";
/// A copy whose source stopped answering, as a file on a drive pulled out
/// does: the part made is gone.
pub const LOST: &[u8] = b"The copy stopped: the file could no longer be read, so nothing was kept";
/// A copy whose source would not open: nothing was made.
pub const UNREAD: &[u8] = b"The file could not be read, so nothing was copied";
/// A copy whose write the disk refused, for no reason Files has words for:
/// the part made is gone.
pub const WRITE_STOPPED: &[u8] =
    b"The copy stopped: the disk refused the write, so nothing was kept";
/// Some of several writes went to a disk served read only.
pub const SOME_CAN_ONLY_READ: &[u8] = b"Some items could not be done: this disk can only be read";
/// A rename, delete or move of a file another app holds open (vfs EBUSY).
pub const IN_USE: &[u8] = b"Another app has it open: close it there, then try again";
/// Some of several were held open by another app.
pub const SOME_IN_USE: &[u8] =
    b"Some items could not be done: another app has them open; close them there, then try again";

/// Whether `err`, a vfs client's refusal, is the store having no room.
pub fn no_space(err: &str) -> bool {
    err == NO_SPACE
}

/// Whether `err`, a vfs client's refusal, is a disk served read only.
pub fn read_only(err: &str) -> bool {
    err == READ_ONLY
}

/// The status for a large copy's write refused with `err`: a full or
/// read-only disk said as such, the client's own words for a refusal it
/// names (as "already exists") kept, and a call that failed in the client
/// ("vfs ...") as WRITE_STOPPED.
pub fn copy_said(err: &'static str) -> &'static [u8] {
    match said(err) {
        words if err.starts_with("vfs ") && words == err.as_bytes() => WRITE_STOPPED,
        words => words,
    }
}

/// The status for a single write refused with `err`.
pub fn said(err: &'static str) -> &'static [u8] {
    if no_space(err) {
        FULL
    } else if read_only(err) {
        CAN_ONLY_READ
    } else if err == DRIVE_REMOVED {
        GONE
    } else if err == BUSY {
        IN_USE
    } else {
        err.as_bytes()
    }
}

/// What a run of writes met: how many were tried and refused, and whether
/// a refusal was the disk being full or served read only.
#[derive(Default)]
pub struct Refusals {
    pub tried: usize,
    pub refused: usize,
    full: bool,
    read_only: bool,
    gone: bool,
    in_use: bool,
}

impl Refusals {
    /// Count one write's answer; true when it was done.
    pub fn note(&mut self, done: Said) -> bool {
        self.tried += 1;
        let Err(err) = done else { return true };
        self.refused += 1;
        self.full |= no_space(err);
        self.read_only |= read_only(err);
        self.gone |= err == DRIVE_REMOVED;
        self.in_use |= err == BUSY;
        false
    }

    /// Whether every write tried was refused.
    pub fn none_done(&self) -> bool {
        self.tried > 0 && self.refused == self.tried
    }

    /// Why none was done, as a vfs refusal `said` words: the full disk, the
    /// read-only one, the drive pulled out or the file held open when one was
    /// met, else `other`.
    pub fn why(&self, other: &'static str) -> &'static str {
        match (self.full, self.read_only, self.gone, self.in_use) {
            (true, _, _, _) => NO_SPACE,
            (_, true, _, _) => READ_ONLY,
            (_, _, true, _) => DRIVE_REMOVED,
            (_, _, _, true) => BUSY,
            _ => other,
        }
    }

    /// The status for the run: `done` when nothing was refused, `none` when
    /// all was, `some` when part was; a full or read-only disk, or a drive
    /// pulled out, or a file another app holds open, is said as such in place
    /// of either of the last two.
    pub fn words(
        &self,
        done: &'static [u8],
        some: &'static [u8],
        none: &'static [u8],
    ) -> &'static [u8] {
        let all = self.none_done();
        match (self.refused, self.full, self.read_only) {
            (0, _, _) => done,
            (_, true, _) if all => FULL,
            (_, true, _) => SOME_FULL,
            (_, _, true) if all => CAN_ONLY_READ,
            (_, _, true) => SOME_CAN_ONLY_READ,
            _ if self.gone && all => GONE,
            _ if self.gone => SOME_GONE,
            _ if self.in_use && all => IN_USE,
            _ if self.in_use => SOME_IN_USE,
            _ if all => none,
            _ => some,
        }
    }
}
