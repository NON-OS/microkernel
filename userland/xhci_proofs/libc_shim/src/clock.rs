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

//! Time: a deadline on the host clock, a yield that yields, and a sleep
//! that sleeps. Yields and sleeps are counted per thread, so a test can tell
//! a wait that parks from one that spins.

use std::cell::Cell;
use std::time::{Duration, Instant};

thread_local! {
    static YIELDS: Cell<u64> = const { Cell::new(0) };
    static SLEPT_MS: Cell<u64> = const { Cell::new(0) };
}

/// Yields made on this thread so far.
pub fn yields() -> u64 {
    YIELDS.with(|c| c.get())
}

/// Milliseconds asked of `mk_idle_ms` on this thread so far.
pub fn slept_ms() -> u64 {
    SLEPT_MS.with(|c| c.get())
}

pub fn mk_idle_ms(ms: u64) -> i64 {
    SLEPT_MS.with(|c| c.set(c.get().saturating_add(ms)));
    std::thread::sleep(Duration::from_millis(ms));
    0
}

/// Milliseconds since the first read of this clock.
pub fn mk_uptime_ms() -> i64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as i64
}

pub struct Deadline {
    end: Instant,
}

impl Deadline {
    pub fn after_ms(timeout_ms: u64) -> Self {
        Self { end: Instant::now() + Duration::from_millis(timeout_ms) }
    }
    pub fn expired(&self) -> bool {
        Instant::now() >= self.end
    }
    /// How long until it is reached, for a test to read the rest it was given.
    pub fn left_ms(&self) -> u128 {
        self.end.saturating_duration_since(Instant::now()).as_millis()
    }
}

pub fn mk_yield() -> i64 {
    YIELDS.with(|c| c.set(c.get().saturating_add(1)));
    std::thread::yield_now();
    0
}
