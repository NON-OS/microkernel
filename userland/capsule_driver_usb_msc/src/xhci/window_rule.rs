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

//! The arithmetic of the windows (window.rs). A request, or a step, sets one
//! hard end for everything done for it; every window opened inside it ends
//! no later, a recovery's own included, and work that needs more than is
//! left is not begun. Pure, so the proofs mount it beside their clock.

/// No hard end set.
pub const NONE: u64 = u64::MAX;

/// Where a window of `ms` opened at `now` ends, under the hard end `hard`.
pub const fn window_end(now: u64, ms: u64, hard: u64) -> u64 {
    let end = now.saturating_add(ms);
    let end = if end < NONE - 1 { end } else { NONE - 1 };
    if end < hard {
        end
    } else {
        hard
    }
}

/// What is left at `now` of the hard end `hard`; all of `cap` with none.
pub const fn room(now: u64, hard: u64, cap: u64) -> u64 {
    if hard == NONE {
        return cap;
    }
    let left = hard.saturating_sub(now);
    if left < cap {
        left
    } else {
        cap
    }
}
