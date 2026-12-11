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

//! The clocks a call reads (call/clock.rs host double): the monotonic
//! clock and the wall clock, each a number a proof sets, in milliseconds.
//! A clock id Linux does not define is None, as there.

use core::sync::atomic::{AtomicU64, Ordering};

static MONOTONIC: AtomicU64 = AtomicU64::new(0);
static WALL: AtomicU64 = AtomicU64::new(0);

/// Set what the monotonic clock and the wall clock read.
pub fn set_now(monotonic: u64, wall: u64) {
    MONOTONIC.store(monotonic, Ordering::Relaxed);
    WALL.store(wall, Ordering::Relaxed);
}

/// Milliseconds on `clock`: CLOCK_REALTIME and its coarse and alarm kin
/// read the wall clock, TAI the wall clock 37 seconds ahead, the rest the
/// monotonic one, as call/clock.rs reads them.
pub fn now_ms(clock: u64) -> Option<u64> {
    let wall = WALL.load(Ordering::Relaxed);
    match clock {
        0 | 5 | 8 => Some(wall),
        11 => Some(wall.saturating_add(37_000)),
        1..=10 => Some(MONOTONIC.load(Ordering::Relaxed)),
        _ => None,
    }
}
