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

// Error mapping for the VFS backend: a plain local error, and a refusal of
// the service, whose status is a negative Linux errno (abi/services.toml
// [vfs.status]), as the io::Error carrying that errno as its raw OS error,
// so its kind and its text are those of Linux and raw_os_error answers it.

use crate::io::Error;

// The store found itself inconsistent: the runtimes report it as EIO.
const EUCLEAN: i32 = 117;
const EIO: i32 = 5;
// The most a status may say as an errno: past it, a status is no errno.
const ERRNO_MAX: i32 = 4095;

pub(crate) fn err(msg: &'static str) -> Error {
    Error::other(msg)
}

pub(crate) fn vfs_err(status: i32) -> Error {
    match status.checked_neg() {
        Some(EUCLEAN) => Error::from_raw_os_error(EIO),
        Some(errno @ 1..=ERRNO_MAX) => Error::from_raw_os_error(errno),
        _ => Error::other("vfs op rejected"),
    }
}
