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

// Error mapping for the VFS backend: a plain local error, and the
// translation of the service negative unix errnos into the ErrorKind
// std callers match on (fs::exists, create_new, and friends), each the kind
// the unix std decodes that errno to, so a program reads a refusal here as
// it would on Linux.

use crate::io::{Error, ErrorKind};

pub(crate) fn err(msg: &'static str) -> Error {
    Error::new(ErrorKind::Other, msg)
}

pub(crate) fn vfs_err(status: i32) -> Error {
    let kind = match status {
        -1 => ErrorKind::PermissionDenied,
        -2 => ErrorKind::NotFound,
        -11 => ErrorKind::WouldBlock,
        -13 => ErrorKind::PermissionDenied,
        -16 => ErrorKind::ResourceBusy,
        -17 => ErrorKind::AlreadyExists,
        -20 => ErrorKind::NotADirectory,
        -21 => ErrorKind::IsADirectory,
        -22 => ErrorKind::InvalidInput,
        -28 => ErrorKind::StorageFull,
        -30 => ErrorKind::ReadOnlyFilesystem,
        -36 => ErrorKind::InvalidFilename,
        -39 => ErrorKind::DirectoryNotEmpty,
        -40 => ErrorKind::FilesystemLoop,
        _ => ErrorKind::Other,
    };
    Error::new(kind, "vfs op rejected")
}
