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

//! One tick of the store: the catalogue, a moving install, the fetcher, what is unasked.

use super::super::asked::Asked;
use super::super::fill_step::Step;
use super::super::local_start::silent;
use super::super::state::State;

pub(super) fn tick(state: &mut State) -> bool {
    /* A store opened before the market registered asks again, a tick
     * at a time, rather than holding "not running yet" until r. */
    if !state.loaded || state.market_not_up() {
        state.refresh();
        return true;
    }
    let moved = state.any_pending() && state.poll_pending();
    let others = poll_others(state);
    let fetched = state.poll_fetch() | state.watch_order() | state.watch_proof();
    let enrolled = state.poll_enrol();
    if moved {
        // "install requested" is stale once the system has said more.
        state.asked = None;
    }
    let filled = state.fill() == Step::Shown;
    moved || others || fetched || enrolled || filled || gave_up(state)
}

/// A start the Terminal did not answer in time is said once, and Enter
/// asks again; a late answer to it is then dropped unread.
fn gave_up(state: &mut State) -> bool {
    if !silent(state.starting, super::super::fill_step::now_ms()) {
        return false;
    }
    state.starting = None;
    state.asked = Some(Asked::TerminalSilent);
    true
}

/// Every few seconds, every Linux listing: an install the Terminal asked
/// for, or one asked before this window opened, shows here as it goes and
/// how it ended, rather than as never asked until `r`.
fn poll_others(state: &mut State) -> bool {
    let now = nonos_libc::mk_uptime_ms();
    if now < state.others_at_ms {
        return false;
    }
    state.others_at_ms = now.saturating_add(3_000);
    state.poll_all()
}
