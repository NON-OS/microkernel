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

//! What Files says when the NØNOS Drive has no room for a write: the store
//! answers ENOSPC, which the vfs client words "no space left". Every place
//! that writes (a new file or folder, a rename, a paste, a duplicate) says
//! the drive is full and what to do, and the drive card shows the space.

use nonos_app_skeleton::clients::vfs::NO_SPACE;

/// A write that did not fit.
pub const FULL: &[u8] = "The NØNOS Drive is full: delete files to make room".as_bytes();
/// Some of several writes did not fit.
pub const SOME_FULL: &[u8] =
    "Some items did not fit: the NØNOS Drive is full; delete files to make room".as_bytes();

/// Whether `err`, a vfs client's refusal, is the store having no room.
pub fn no_space(err: &str) -> bool {
    err == NO_SPACE
}

/// The status for a single write refused with `err`.
pub fn said(err: &'static str) -> &'static [u8] {
    if no_space(err) {
        FULL
    } else {
        err.as_bytes()
    }
}
