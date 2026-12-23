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

//! What a refused listing tells a directory open: the reason the store
//! gives for the errno vfs answered, and the errno a guest is given. vfs
//! answers ENOENT for a name no toolchain holds, EIO for a refused one and
//! EAGAIN while the kernel has not listed them yet; a guest walking a tree
//! gives up on EACCES but asks again on EAGAIN, so each keeps its name.

use crate::linux::abi::errno;

/// The reason a listing refused with the vfs `status` carries.
#[must_use]
pub fn reason(status: i32) -> &'static str {
    match status {
        -2 => "not found",
        -5 => "input/output error",
        -11 => "try again",
        -20 => "not a directory",
        -13 => "access denied",
        _ => "vfs list failed",
    }
}

/// The errno a directory open answers for a listing refused with `why`;
/// any reason without a Linux name stays EACCES, as it always was.
#[must_use]
pub fn dir_errno(why: &str) -> i64 {
    match why {
        "not found" => errno::ENOENT,
        "input/output error" => errno::EIO,
        "try again" => errno::EAGAIN,
        "not a directory" => errno::ENOTDIR,
        _ => errno::EACCES,
    }
}
