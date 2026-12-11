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

//! When the `run` frame loop ticks the app, pure.
//!
//! The ticks stand on a grid of the interval of the app from its first tick, not
//! an interval after the moment the last one was noticed: the loop wakes a
//! millisecond or two after a deadline, and counting from the wake stretched
//! every frame by that much, so an app ticking every 16 ms ran at 58 or 59
//! frames a second instead of 62. A loop that falls more than a whole
//! interval behind (a long paint, a busy CPU) starts the grid again from now
//! rather than ticking twice to catch up: a missed frame is not drawn late.

/// The tick due at `now`, if any: `Some(new_last)` ticks and records
/// `new_last` as the place of the tick on the grid; `None` waits. `last` is the
/// the grid place of last tick, None before the first. A clock that went back
/// ticks at once and restarts the grid.
pub const fn due(last: Option<i64>, now: i64, interval: i64) -> Option<i64> {
    let Some(last) = last else {
        return Some(now);
    };
    let interval = if interval < 0 { 0 } else { interval };
    let since = now.saturating_sub(last);
    if since < 0 || interval == 0 {
        return Some(now);
    }
    if since < interval {
        return None;
    }
    if since >= interval.saturating_mul(2) {
        return Some(now);
    }
    Some(last.saturating_add(interval))
}

/// Milliseconds from `now` to the next tick on the grid; zero when it is due.
pub const fn left(last: Option<i64>, now: i64, interval: i64) -> i64 {
    let Some(last) = last else {
        return 0;
    };
    let since = now.saturating_sub(last);
    if since < 0 {
        return 0;
    }
    let left = interval.saturating_sub(since);
    if left < 0 {
        0
    } else {
        left
    }
}
