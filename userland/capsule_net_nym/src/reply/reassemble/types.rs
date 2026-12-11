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

//! The bounds on what reassembly holds, what one fragment amounted to, and
//! the record of part-built and recently finished messages.

use alloc::vec::Vec;

use super::super::assembly::Assembly;

/// How many part-built messages may wait at once.
///
/// A browser fetches concurrently and an exit answers a TLS flight as dozens
/// of messages sent back to back, each split over two or more packets whose
/// mix delays are drawn separately, so many sets are half done at any moment.
/// Eight was not enough: a ninth set evicted the oldest, its missing pieces
/// arrived to find nothing, the message was gone for good, and the stream
/// behind it waited on a number nobody would send again.
pub const MAX_PENDING: usize = 64;

/// The largest message one set may rebuild to. A proxied read is a few
/// kilobytes; a set claiming far more is refused before anything is held for
/// it rather than discovered once it has filled the pool.
pub const MESSAGE_MAX: usize = 512 * 1024;

/// Payload bytes all part-built messages may hold together. Past it the set
/// heard from least recently is abandoned to make room.
pub const PENDING_BYTES_MAX: usize = 2 * 1024 * 1024;

/// How long a set may go without a fragment before it is abandoned. The far
/// end resends a lost fragment once its acknowledgement fails to return, so a
/// set that has heard nothing for this long has been given up on there too.
pub const STALE_MS: i64 = 90_000;

/// Sets recently completed, remembered so a late copy of one of their
/// fragments is not taken for the start of a new message. The far end
/// resends a fragment whose acknowledgement was slow, and the copy can land
/// after the message it belongs to has already been delivered.
pub const RECENT_DONE: usize = 256;

/// What one fragment amounted to.
pub enum Collected {
    /// It completed a message, which is handed back whole.
    Complete(Vec<u8>),
    /// It was placed; the message is still missing pieces.
    Held,
    /// A copy of a fragment already held or already delivered.
    Duplicate,
    /// Not a fragment, or one that claims more than this will hold.
    Refused,
}

/// Messages being put back together from the fragments they arrived as.
pub struct Reassembly {
    pub(super) pending: Vec<Assembly>,
    pub(super) bytes: usize,
    /// Owner and set id of each set recently completed.
    pub(super) done: [(u64, i32); RECENT_DONE],
    pub(super) done_len: usize,
    pub(super) done_next: usize,
}

impl Default for Reassembly {
    fn default() -> Self {
        Self::new()
    }
}

impl Reassembly {
    pub const fn new() -> Self {
        Self {
            pending: Vec::new(),
            bytes: 0,
            done: [(0, 0); RECENT_DONE],
            done_len: 0,
            done_next: 0,
        }
    }

    /// Part-built messages held now.
    pub fn pending(&self) -> usize {
        self.pending.len()
    }

    /// Payload bytes held for them.
    pub fn held_bytes(&self) -> usize {
        self.bytes
    }
}
