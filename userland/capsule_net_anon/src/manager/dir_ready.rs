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

//! A consensus drew a path and is installed: the no-path verdict ends, and
//! the next fetch is scheduled.

use nonos_libc::crypto_random;

use super::availability::Why;
use super::fetch_rule::next_fetch;
use super::state::Manager;

/// A consensus drew a path: the no-path verdict ends here, whatever deadline
/// has passed, and is never left standing behind a directory that works.
pub(super) fn drew_a_path(state: &mut Manager, now: u64) {
    state.no_path = 0;
    if state.last == Some(Why::NoPath) {
        state.last = None;
    }
    /* The next fetch, as the client of Tor schedules it (fetch_rule.rs). */
    let mut bytes = [0u8; 8];
    let _ = crypto_random(bytes.as_mut_ptr(), bytes.len());
    let (va, fu, vu) = (state.valid_after, state.fresh_until, state.valid_until);
    state.retry_after = next_fetch(va, fu, vu, u64::from_le_bytes(bytes), now);
}
