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
//! The two pieces of a ustar header that are not plain copies: a number in
//! octal, and a path split between the prefix and name fields.

use super::{TarRefused, NAME, PREFIX};

/// `value` in octal, zero-padded to fill `field` but its last byte, a NUL.
pub(super) fn octal(field: &mut [u8], mut value: u64) {
    let digits = field.len() - 1;
    for i in (0..digits).rev() {
        field[i] = b'0' + (value & 7) as u8;
        value >>= 3;
    }
    field[digits] = 0;
}

/// The path as ustar (prefix, name), or refused.
pub(super) fn split(path: &str) -> Result<(&str, &str), TarRefused> {
    let bad = |part: &str| part.is_empty() || part == "." || part == "..";
    if path.starts_with('/') || path.split('/').any(bad) {
        return Err(TarRefused::Name);
    }
    if path.len() <= NAME {
        return Ok(("", path));
    }
    path.match_indices('/')
        .map(|(i, _)| (&path[..i], &path[i + 1..]))
        .find(|(prefix, name)| prefix.len() <= PREFIX && name.len() <= NAME)
        .ok_or(TarRefused::Name)
}
