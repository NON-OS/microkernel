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

//! Choosing which circuit a new stream goes down.

use crate::circuit::{may_ride, Isolation};
use crate::trace;

use super::super::spread_rule::rank;
use super::super::state::Manager;
use super::circuit_fits::scan;
pub(super) use super::circuit_fits::{fits, usable};

/*
 * Taking the first open circuit every time is what made browsing over the mixnet
 * exit roulette: one exit carried the whole session, and when that exit blocked
 * the port or sat on a blocklist every page failed with no way out of it. So this
 * prefers a circuit that has actually delivered payload, skips one that has
 * failed twice without ever delivering, retires one too old for new streams, and
 * spreads consecutive streams across what is left instead of stacking them.
 *
 * An install goes down the warm circuit while it takes streams, and down the
 * others by the same rule when it does not; no other stream goes down it.
 * An install's several streams each take a circuit none of its others is on
 * while one is open (spread_rule.rs). Of those, only a circuit whose exit
 * takes the stream's port is taken at all; every circuit drawn for the web
 * ports takes 80 and 443, as before.
 */

pub(super) fn pick(
    state: &mut Manager,
    now: u64,
    port: u16,
    install: bool,
    caller: u32,
    iso: Isolation,
) -> Option<usize> {
    let (cursor, n) = (state.circuit_cursor, state.circuits.len());
    /* Never a circuit another key has ridden (circuit/isolation.rs). */
    let takes = |i: usize| {
        may_ride(state.circuits[i].isolation, iso)
            && usable(state, i, now, install)
            && fits(state, i, port)
    };
    let mine = |i: usize| {
        let id = state.circuits[i].id;
        caller != 0
            && state
                .streams
                .iter()
                .any(|s| s.caller == caller && s.circuit == id && s.stage.is_live())
    };
    let ranked = |i: usize| {
        let c = &state.circuits[i];
        takes(i).then(|| rank(install, c.warm, c.proven, install && mine(i))).flatten()
    };
    let best_rank = (0..n).filter_map(ranked).min();
    let best = best_rank.and_then(|r| scan(n, cursor, |i| ranked(i) == Some(r)));
    if install {
        trace::say(match best {
            Some(i) if state.circuits[i].warm => b"install stream on the warm circuit",
            Some(_) => b"install stream on a general circuit",
            None => b"install stream, no circuit open for it",
        });
    }
    let best = best?;
    state.circuit_cursor = best.wrapping_add(1);
    Some(best)
}
