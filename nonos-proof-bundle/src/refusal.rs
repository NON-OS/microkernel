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

//! Why a file is not an NPSB1 bundle, or why one cannot be written.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    /// Shorter than a head and a digest, or longer than `MAX_BYTES`.
    Size,
    /// Not `"NPSB"`, or a version other than 1.
    Magic,
    /// A flag bit set: version 1 defines none.
    Flags,
    /// No entry, or more than `MAX_ENTRIES`.
    Count,
    /// A kind word this version does not define.
    Kind,
    /// Entries out of kind order, or a kind above or below its bounds.
    Order,
    /// An empty entry, or one that runs past the digest.
    Length,
    /// Bytes between the last entry and the digest.
    Trailing,
    /// The digest is not the sha256 of the bytes before it.
    Digest,
    /// The output buffer is smaller than the bundle.
    Space,
}
