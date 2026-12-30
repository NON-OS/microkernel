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

// Turn a vfs errno reply into a short human message so a caller can surface the
// real reason a request failed instead of one generic string. Values mirror the
// service's errno table.
/// What `errmsg` says for ENOSPC: the store has no room for the write.
pub const NO_SPACE: &str = "no space left";
/// What `errmsg` says for EROFS: the disk, or the tree, is served read only.
pub const READ_ONLY: &str = "read-only";
/// What `errmsg` says for EBUSY: another program holds the file open.
pub const BUSY: &str = "busy";

#[must_use]
pub fn errmsg(status: i32) -> &'static str {
    match status {
        -2 => "not found",
        -5 => "input/output error",
        -9 => "bad handle",
        -11 => "try again",
        -13 => "access denied",
        -16 => BUSY,
        -17 => "already exists",
        // vfs answers ENODEV for a keep no disk took: the drive holding the
        // store was pulled out, or no drive holds it.
        -19 => "drive removed",
        -20 => "not a directory",
        -21 => "is a directory",
        -22 => "invalid request",
        -28 => NO_SPACE,
        -30 => READ_ONLY,
        -39 => "directory not empty",
        -90 => "too large",
        _ => "operation failed",
    }
}

/// Why a read was refused: a device that failed it is named, as `errmsg`
/// names EIO, and every other refusal stays the one read failure the apps
/// word as a file that could not be read.
#[must_use]
pub fn read_refused(status: i32) -> &'static str {
    match status {
        -5 => errmsg(status),
        _ => "vfs read failed",
    }
}
