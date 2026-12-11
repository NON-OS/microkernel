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

//! When to dial a gateway again, and when to stop.
//!
//! A gateway that registers the client and then refuses what it seals under
//! the key the gateway derived (a key mismatch) either closes the link at the
//! first sealed send, or keeps it open and answers each frame with a
//! clear-text error. Redialling every idle tick, about 400 ms, with the
//! backoff reset on each lost link and the error frame only logged, would go
//! on forever. So a link counts as having worked only once something sealed
//! under the keys of the client came back through it, or it stayed up
//! `PROVEN_MS`; one lost sooner, or dropped for refusing the client, is a
//! failure, the wait doubles, and
//! `MAX_UNPROVEN` in a row make the mixnet unavailable for `COOLDOWN_MS`:
//! nothing is dialled, clients get E_NO_GATEWAY, then one link is tried.
//!
//! The link is a WebSocket over plain TCP and its control frames are not
//! authenticated: anyone on the path can inject errors and so push the
//! mixnet to unavailable. That is no more than cutting the connection, which
//! they can already do, and the state sends nothing; net.sockets answers
//! E_NO_TRANSPORT for a mixnet socket, never a direct one.
//!
//! Pure: the clock is passed in, so the rules run on the host.

mod dial;
mod link;
mod state;

pub use state::{Lost, State};

/// Ceiling on the wait between dials, in idle ticks.
pub const MAX_BACKOFF: usize = 64;
/// How long a link must stay up to count as having worked without traffic.
pub const PROVEN_MS: i64 = 60_000;
/// Failed links in a row before the mixnet is declared unavailable.
pub const MAX_UNPROVEN: u32 = 5;
/// How long the mixnet stays unavailable before one more link is tried.
pub const COOLDOWN_MS: i64 = 300_000;
/// Gateway errors that drop a link that has carried nothing back.
pub const MAX_REFUSALS_UNPROVEN: u32 = 3;
/// Gateway errors in a row, nothing carried back between, that drop a link
/// that had worked.
pub const MAX_REFUSALS: u32 = 8;

/// The dial state; `skip` idle ticks still to sit out, `backoff` the next
/// wait, `failures` in a row without a link that worked.
#[derive(Debug)]
pub struct LinkHealth {
    state: State,
    skip: usize,
    backoff: usize,
    failures: u32,
}
