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

//! The directory a new directory goes in, as mkdir(2) asks for it: there
//! and a directory, else ENOENT or ENOTDIR. Pure, so the proofs read it.

/// What the parent of a new name is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Parent {
    /// A directory: the new name may go in it.
    Dir,
    /// Something that is not a directory: ENOTDIR.
    NotDir,
    /// Nothing: ENOENT.
    Missing,
}

/// The parent of the absolute path `at`, its trailing slashes dropped
/// first; None for the root, whose parent is itself.
pub fn parent_of(at: &[u8]) -> Option<&[u8]> {
    let mut end = at.len();
    while end > 1 && at[end - 1] == b'/' {
        end -= 1;
    }
    match at[..end].iter().rposition(|&b| b == b'/') {
        Some(0) if end > 1 => Some(b"/"),
        Some(0) | None => None,
        Some(i) => Some(&at[..i]),
    }
}

/// The parent as a look at it found it: its size and whether it is a
/// directory, or nothing.
pub fn parent_is(found: Option<(u64, bool)>) -> Parent {
    match found {
        Some((_, true)) => Parent::Dir,
        Some((_, false)) => Parent::NotDir,
        None => Parent::Missing,
    }
}
