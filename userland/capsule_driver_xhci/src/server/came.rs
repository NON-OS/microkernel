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

//! When a request came, and whether it waited past what its caller waits.
//! This server answers one request at a time, so a request that comes
//! while another is served waits in the inbox. Its waits are held to
//! `REQUEST_WAITS_MS` from when it came, not from when it is taken: a
//! request taken after a long one then still has its answer before its
//! caller stops waiting. One taken with nothing of that time left is
//! answered `E_AGAIN` at once, untouched: begun, it would cost an abort of
//! its own past the wait of its caller. Status requests touch no ring and
//! are answered whatever. Pure, so the proofs read it.

use crate::controller::budget::REQUEST_WAITS_MS;

/// When a request taken at `now_ms` came: the uptime the kernel stamped it
/// with when it was queued, or `now_ms` for no stamp or a stamp later than
/// `now_ms`.
pub const fn came(queued_ms: u64, now_ms: u64) -> u64 {
    if queued_ms == 0 || queued_ms > now_ms {
        now_ms
    } else {
        queued_ms
    }
}

/// Whether a request that came at `came_ms`, taken at `now_ms`, is answered
/// `E_AGAIN` without being served: it has no time left for a wait, and is
/// not a status request.
pub const fn too_late(status: bool, came_ms: u64, now_ms: u64) -> bool {
    !status && now_ms.saturating_sub(came_ms) >= REQUEST_WAITS_MS
}
