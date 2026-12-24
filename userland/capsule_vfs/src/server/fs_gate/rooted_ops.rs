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
//! The ops a caller held to a file root may make (rooted.rs), and how many
//! paths each names.

use crate::protocol::{
    OP_CHMOD, OP_CLOSE, OP_CLOSE_LAST, OP_COPY, OP_DIRSTAT, OP_HEALTHCHECK, OP_LIST, OP_LOCK,
    OP_MKDIR, OP_OPEN, OP_PREAD, OP_PWRITE, OP_READ, OP_READLINK, OP_RENAME, OP_RMDIR, OP_SEEK,
    OP_SETTIMES, OP_STAT, OP_SYMLINK, OP_TRUNCATE, OP_UNLINK, OP_WRITE,
};

/// Whether a rooted caller may make `op` at all.
pub fn rooted_op(op: u16) -> bool {
    matches!(
        op,
        OP_OPEN
            | OP_STAT
            | OP_LIST
            | OP_MKDIR
            | OP_UNLINK
            | OP_RMDIR
            | OP_RENAME
            | OP_COPY
            | OP_TRUNCATE
            | OP_CHMOD
            | OP_SETTIMES
            | OP_DIRSTAT
            | OP_CLOSE
            | OP_CLOSE_LAST
            | OP_READ
            | OP_WRITE
            | OP_PREAD
            | OP_PWRITE
            | OP_SEEK
            | OP_LOCK
            | OP_HEALTHCHECK
            | OP_SYMLINK
            | OP_READLINK
    )
}

/// How many paths `op` names: what a request must carry for the root to be
/// asked about each. A handle op names none; its handle came from an open
/// this gate already held to the root, and handles are the process.
pub(super) fn paths_named(op: u16) -> usize {
    match op {
        OP_RENAME | OP_COPY => 2,
        OP_CLOSE | OP_READ | OP_WRITE | OP_PREAD | OP_PWRITE | OP_SEEK | OP_LOCK
        | OP_HEALTHCHECK => 0,
        _ => 1,
    }
}
