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
//! How much of a directory response is held before it is given up, as a pure
//! rule. DirPort answers are plain HTTP, so anyone on the path can answer for
//! an authority, and a reader that kept everything sent for the thirty seconds
//! a read may take would hold whatever that sender chose. The body is inflated
//! to at most directory::fetch::response::INFLATED_MAX (8 MiB), and a zlib
//! stream whose output fits that is never longer than it plus its framing:
//! stored blocks add five bytes per 64 KiB. So a response longer than that
//! bound and one more block of room can never inflate, and is dropped as it
//! grows past that.
//!
//! No crate paths here, so the host proofs mount this file as it is.

/// The most response bytes, headers included, a directory fetch holds.
pub const MOST: usize = 8 * 1024 * 1024 + 64 * 1024;

/// Whether `read` more bytes may join the `held` already in hand.
pub fn fits(held: usize, read: usize) -> bool {
    held.checked_add(read).is_some_and(|n| n <= MOST)
}
