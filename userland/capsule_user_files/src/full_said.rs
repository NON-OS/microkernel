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

//! Said on the console when a person's file meets a full disk: the kernel
//! answers a write the data volume has no room for ENOSPC, and the file is
//! not saved. Said once when the disk fills, and once more only after a
//! write has landed again, so a file of many chunks says it once. Pure, so
//! user_files_proofs holds it; volume.rs keeps the state.

use nonos_user_files::errno::{Errno, ENOSPC};

/// The line for a write a full disk had no room for.
pub const FULL: &[u8] = b"[USER-FILES] The disk is full; the file was not saved";

/// Whether the disk is full after a write that ended in `r`, given
/// `was_full`, and the line to say: only when it has just filled.
pub fn said(was_full: bool, r: &Result<(), Errno>) -> (bool, Option<&'static [u8]>) {
    match r {
        Err(ENOSPC) => (true, if was_full { None } else { Some(FULL) }),
        Ok(()) => (false, None),
        Err(_) => (was_full, None),
    }
}
