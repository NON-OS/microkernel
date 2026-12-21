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

//! Stands in for libc `mk_uptime_ms`, the monotonic milliseconds since boot,
//! at a time each test sets.

use std::cell::Cell;

thread_local! {
    static NOW_MS: Cell<i64> = const { Cell::new(0) };
}

/// The milliseconds the next calls answer; a negative value is a failing clock.
pub fn set_ms(ms: i64) {
    NOW_MS.with(|n| n.set(ms));
}

pub fn mk_uptime_ms() -> i64 {
    NOW_MS.with(Cell::get)
}
