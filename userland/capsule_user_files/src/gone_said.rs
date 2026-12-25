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

//! Said on the console when a person's file meets a drive pulled out: the
//! kernel answers a write to a data volume whose disk went away ENODEV, and
//! the file is not saved. Said once when the drive goes, and once more only
//! after a write has landed again, so a file of many chunks says it once.
//! Pure, so user_files_proofs holds it; volume.rs keeps the state.

use nonos_user_files::errno::{Errno, ENODEV};

/// The line for a write a pulled drive did not take.
pub const GONE: &[u8] = b"[USER-FILES] The drive was removed; the file was not saved";

/// Whether the drive is gone after a write that ended in `r`, given
/// `was_gone`, and the line to say: only when it has just gone.
pub fn said(was_gone: bool, r: &Result<(), Errno>) -> (bool, Option<&'static [u8]>) {
    match r {
        Err(ENODEV) => (true, if was_gone { None } else { Some(GONE) }),
        Ok(()) => (false, None),
        Err(_) => (was_gone, None),
    }
}
