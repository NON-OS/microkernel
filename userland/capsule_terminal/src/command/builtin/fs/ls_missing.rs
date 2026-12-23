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
//! is not there. The shell expands no wildcard, so `ls /dir/*` asks for a
//! directory named `*`; an empty listing alone reads as an empty folder,
//! so a stat of the operand tells the two apart.

use alloc::vec::Vec;

/// The error line for `dir` when its stat answered `found`: None when it
/// is there, an empty directory or a file, so the empty listing stands.
pub fn missing_line(dir: &[u8], found: Result<Option<(u64, bool)>, &str>) -> Option<Vec<u8>> {
    let why: &[u8] = match found {
        Ok(Some(_)) => return None,
        Ok(None) => b"No such file or directory",
        Err(e) => e.as_bytes(),
    };
    let shown = match dir.strip_suffix(b"/") {
        Some(trimmed) if !trimmed.is_empty() => trimmed,
        Some(_) | None => dir,
    };
    let mut line = Vec::from(&b"ls: cannot access '"[..]);
    line.extend_from_slice(shown);
    line.extend_from_slice(b"': ");
    line.extend_from_slice(why);
    Some(line)
}
