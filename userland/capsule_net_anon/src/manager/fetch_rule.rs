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

//! When the next consensus is fetched: Tor's own client rule, as a pure
//! function, so the proofs hold it.
//!
//! A consensus is fetched again at a random time from fresh-until plus three
//! quarters of the fresh interval, through seven eighths of what is left
//! before valid-until (tor-0.4.9.17 networkstatus.c,
//! update_consensus_networkstatus_fetch_time_impl, an ordinary client). For
//! the hourly network that is between 1 h 45 and about 2 h 50 after
//! valid-after: every mirror holds the next one by then, and clients spread
//! their fetches across the window. A fetched consensus no newer than the one
//! in hand is not installed, and the fetch is tried again later; before this
//! the client fetched the moment fresh-until passed, and a mirror still
//! serving the current hour's consensus sent it round again at once.

/// The wait before asking again after a fetched consensus was no newer.
pub const NOT_NEWER_SECONDS: u64 = 300;

/// The soonest a fetch is scheduled after the consensus in hand was
/// installed, whatever the clock says of its window.
pub const FLOOR_SECONDS: u64 = 60;

/// The window the next fetch falls in: its start, and its length (at least 1).
pub fn window(valid_after: u64, fresh_until: u64, valid_until: u64) -> (u64, u64) {
    let interval = fresh_until.saturating_sub(valid_after);
    let mut start = fresh_until.saturating_add(interval.saturating_mul(3) / 4);
    let span = (valid_until.saturating_sub(start).saturating_mul(7) / 8).max(1);
    if start.saturating_add(span) >= valid_until {
        start = valid_until.saturating_sub(span + 1);
    }
    (start, span)
}

/// When the next consensus is fetched, from the window and `random`, never
/// sooner than FLOOR_SECONDS after `now`.
pub fn next_fetch(
    valid_after: u64,
    fresh_until: u64,
    valid_until: u64,
    random: u64,
    now: u64,
) -> u64 {
    let (start, span) = window(valid_after, fresh_until, valid_until);
    start.saturating_add(random % span).max(now.saturating_add(FLOOR_SECONDS))
}

/// Whether a fetched consensus replaces the one in hand: only a newer one.
pub fn newer(held_valid_after: u64, fetched_valid_after: u64) -> bool {
    fetched_valid_after > held_valid_after
}
