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

//! The line `ls` prints for a directory operand that listed nothing and
//! is not there, or whose listing vfs refused. The shell expands no wildcard, so `ls /dir/*` asks for a
//! directory named `*`; an empty listing alone reads as an empty folder,
//! so a stat of the operand tells the two apart.

use alloc::vec::Vec;

use nonos_shell::edit::shown::shown as as_shown;

use super::fs_said::{cannot, strerror, told_words, ENOENT};

/// The error line for `dir` when its stat answered `found`: None when it
/// is there, an empty directory or a file, so the empty listing stands.
/// A stat the vfs client refused is said in the words of its errno, which
/// `errmsg` names.
pub fn missing_line(
    dir: &[u8],
    found: Result<Option<(u64, bool)>, &str>,
    errmsg: fn(i32) -> &'static str,
) -> Option<Vec<u8>> {
    let why = match found {
        Ok(Some(_)) => return None,
        Ok(None) => strerror(ENOENT),
        Err(e) => told_words(e, errmsg),
    };
    Some(cannot_access(dir, why))
}

/// The words for a listing vfs refused with `status`, as strerror says it.
#[must_use]
pub fn status_words(status: i32) -> &'static [u8] {
    strerror(status)
}

/// `ls: cannot access '<dir>': <why>`, the directory without its slash and
/// as a line shows it.
#[must_use]
pub fn cannot_access(dir: &[u8], why: &[u8]) -> Vec<u8> {
    let shown = match dir.strip_suffix(b"/") {
        Some(trimmed) if !trimmed.is_empty() => trimmed,
        Some(_) | None => dir,
    };
    cannot(b"ls", b"access", &as_shown(shown), why)
}
