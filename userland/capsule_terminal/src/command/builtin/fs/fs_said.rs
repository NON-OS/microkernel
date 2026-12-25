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

//! The error lines of the file commands, in the words strerror gives each
//! errno and never its number: `cd: <path>: <why>` and `cat: <path>:
//! <why>`, `rm: cannot remove '<path>': <why>`, `ls: cannot access
//! '<path>': <why>`. The path is the operand as it was typed.

use alloc::vec::Vec;

pub const ENOENT: i32 = -2;
pub const EIO: i32 = -5;
pub const ENOTDIR: i32 = -20;
pub const ENAMETOOLONG: i32 = -36;

/// The errnos vfs answers with: each one errmsg has its own message for.
pub const VFS_ERRNOS: [i32; 15] =
    [-2, -5, -9, -11, -13, -16, -17, -19, -20, -21, -22, -28, -30, -39, -90];

/// What strerror says of `status`, an errno as vfs answers it, negative.
/// One it does not know is said as an input/output error: a number would
/// mean nothing to the person reading it.
#[must_use]
pub fn strerror(status: i32) -> &'static [u8] {
    match status {
        -1 => b"Operation not permitted",
        -2 => b"No such file or directory",
        -9 => b"Bad file descriptor",
        -11 => b"Resource temporarily unavailable",
        -12 => b"Cannot allocate memory",
        -13 => b"Permission denied",
        -16 => b"Device or resource busy",
        -17 => b"File exists",
        -19 => b"No such device",
        -20 => b"Not a directory",
        -21 => b"Is a directory",
        -22 => b"Invalid argument",
        -24 => b"Too many open files",
        -27 => b"File too large",
        -28 => b"No space left on device",
        -30 => b"Read-only file system",
        -36 => b"File name too long",
        -39 => b"Directory not empty",
        -90 => b"Message too long",
        _ => b"Input/output error",
    }
}

/// The words for a refusal the vfs client handed back as its message
/// `told`: those of the errno `errmsg` gives that message for; a path vfs
/// cannot take is too long, and any other failure of the client itself, a
/// reply that did not come or did not parse, is an input/output error.
#[must_use]
pub fn told_words(told: &str, errmsg: fn(i32) -> &'static str) -> &'static [u8] {
    if told == "vfs path invalid" {
        return strerror(ENAMETOOLONG);
    }
    match VFS_ERRNOS.iter().find(|&&e| errmsg(e) == told) {
        Some(&e) => strerror(e),
        None => strerror(EIO),
    }
}

/// `<cmd>: <path>: <why>`, as cd, cat and the other readers say it.
#[must_use]
pub fn said(cmd: &[u8], path: &[u8], why: &[u8]) -> Vec<u8> {
    let mut line = Vec::with_capacity(cmd.len() + path.len() + why.len() + 4);
    for part in [cmd, b": ", path, b": ", why] {
        line.extend_from_slice(part);
    }
    line
}

/// `<cmd>: cannot <verb> '<path>': <why>`, as rm and ls say it.
#[must_use]
pub fn cannot(cmd: &[u8], verb: &[u8], path: &[u8], why: &[u8]) -> Vec<u8> {
    let mut line = Vec::with_capacity(cmd.len() + verb.len() + path.len() + why.len() + 14);
    for part in [cmd, b": cannot ", verb, b" '", path, b"': ", why] {
        line.extend_from_slice(part);
    }
    line
}
