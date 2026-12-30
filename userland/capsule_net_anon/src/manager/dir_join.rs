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

//! Bringing microdescriptors in one request at a time.

use crate::path::{draw_path, short_of};
use crate::trace;

use super::availability::Why;
use super::dir_micro::gather_one;
use super::dir_ready::drew_a_path;
use super::dir_refresh::refresh;
use super::no_path_rule::seconds;
use super::relays::join;
use super::state::{Bootstrap, Manager};

/*
 * One request per turn, and the relay set rebuilt after each. Waiting for all
 * fifty five before answering anything cost minutes of a frozen serve loop to
 * gain relays a first circuit does not need: a path wants one guard, one middle
 * and one exit that survive the weights and the network rule, and a few hundred
 * relays already offer that. The rest keep arriving behind a working transport
 * and widen the pool as they land.
 */

/// Fetch the next batch and promote to Ready once a path can be drawn.
pub fn tick(state: &mut Manager, now: u64) {
    let batch = gather_one(state);
    if batch.added == 0 && !batch.last {
        return;
    }
    if state.refreshing {
        return refresh(state, batch.last, now);
    }
    (state.relays, state.exits.ports) = join(&state.entries, &state.micro);
    if draw_path(&state.relays, &state.weights).is_some() {
        trace::say_two(b"directory usable", state.relays.len() as u64, state.entries.len() as u64);
        drew_a_path(state, now);
        state.bootstrap = Bootstrap::Ready;
        return;
    }
    if batch.last {
        /*
         * Every batch asked for and still no path. Not a stall to sit in: the
         * consensus may have been served with microdescriptors the authorities no
         * longer hold, so the whole document is dropped and fetched again rather
         * than retried against the same digests for ever. Not at once, though:
         * a network that cannot give a path now gives the same answer on the
         * next turn (no_path_rule.rs).
         */
        trace::say(b"every microdescriptor asked for and no path");
        let why = short_of(&state.relays, &state.weights);
        no_path(state, why, now);
    }
}

/// A Ready directory's next batch: the relays joined again with what it
/// brought, and the ring said whole once every batch was asked for.
pub(super) fn widen(state: &mut Manager) {
    let batch = gather_one(state);
    if batch.added > 0 {
        (state.relays, state.exits.ports) = join(&state.entries, &state.micro);
    }
    if batch.last {
        trace::say_two(b"hsdir ring whole", state.relays.len() as u64, state.entries.len() as u64);
    }
}

/// Say why a whole join drew no path, `why` being the hop nothing may fill,
/// and wait before fetching again. Past the cold deadline, or once the
/// directory serving meanwhile expires, Tor is unavailable for this reason.
pub(super) fn no_path(state: &mut Manager, why: Option<&'static [u8]>, now: u64) {
    trace::say(why.unwrap_or(b"each hop has a candidate: no random bytes to draw with"));
    state.last = Some(Why::NoPath);
    state.no_path = state.no_path.saturating_add(1);
    let wait = seconds(state.no_path);
    trace::say_num(b"directory refetches after seconds", wait);
    state.retry_after = now.saturating_add(wait);
    state.bootstrap = Bootstrap::Anchored;
}
