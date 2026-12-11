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

//! The bounds a capsule blob is held to before any slice of it exists. The
//! link places every capsule piece in `.nonos.capsules`, between
//! `__nonos_capsules_start` and `__nonos_capsules_end`, each piece between
//! its own start and end symbols; `span` takes the addresses of all four and
//! answers the length of the piece, or why it is refused. It reads no memory, so
//! it is the whole check, and the host tests hold it to every case.

/// Why the symbols of a blob were refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlobFault {
    /// The end of the blob lies before its start.
    Reversed,
    /// Some of the blob lies outside the capsules section, or the section
    /// own end lies before its start.
    Outside,
    /// The blob holds no bytes: a capsule piece is never empty.
    Empty,
}

/// The length of the blob `start..end` when it lies inside the section
/// `lo..hi` and holds at least one byte.
pub const fn span(start: usize, end: usize, lo: usize, hi: usize) -> Result<usize, BlobFault> {
    if end < start {
        return Err(BlobFault::Reversed);
    }
    if hi < lo || start < lo || end > hi {
        return Err(BlobFault::Outside);
    }
    if end == start {
        return Err(BlobFault::Empty);
    }
    Ok(end - start)
}
