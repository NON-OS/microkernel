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

//! The ledger bounds and the records it keeps and hands back: a fragment
//! held, one taken out to send again, and what a sweep found.

use alloc::vec::Vec;

/// Bytes naming a fragment: its set id and its position.
pub const LEDGER_FRAG_ID: usize = 5;

/// Bytes naming a recipient: identity, encryption key, gateway.
pub const LEDGER_RECIPIENT: usize = 96;

/// Sends a fragment gets in all, the first one included.
///
/// The reference client resends without a limit. Here a fragment that has not
/// arrived after this many tries, with the wait doubling between them, is past
/// the minute a reader waits for an answer, and holding it longer only keeps
/// memory for a stream that has already been given up on.
pub const MAX_SENDS: u8 = 6;

/// The most fragments held at once, and the most plaintext bytes.
///
/// A top up of a hundred reply blocks is about seventy fragments, so this is
/// a few such messages in flight. Past it the oldest is let go: it has had the
/// longest to arrive, and a ledger that grew without a bound would turn a
/// lossy network into an exhausted heap.
pub const MAX_HELD: usize = 256;
pub const MAX_HELD_BYTES: usize = 640 * 1024;

/// Longest wait between two sends of one fragment.
pub const MAX_WAIT_MS: i64 = 16_000;

/// One fragment waiting on its acknowledgement.
pub struct Outstanding {
    pub frag_id: [u8; LEDGER_FRAG_ID],
    pub recipient: [u8; LEDGER_RECIPIENT],
    pub fragment: Vec<u8>,
    /// When it is resent if no acknowledgement has come.
    pub due_ms: i64,
    /// How long the last send was given.
    pub wait_ms: i64,
    pub sends: u8,
}

/// A fragment to send again, taken out of the ledger until it is.
pub struct Resend {
    pub frag_id: [u8; LEDGER_FRAG_ID],
    pub fragment: Vec<u8>,
    pub sends: u8,
    pub wait_ms: i64,
}

/// What a sweep found.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Swept {
    /// Fragments for a recipient no longer in use, dropped.
    pub stale: usize,
    /// Fragments out of tries, dropped.
    pub given_up: usize,
}
