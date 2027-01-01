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

//! A clock the proof owns. A yield moves it one millisecond, so a capsule loop
//! that waits for a deadline reaches it.

use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};

static NOW_MS: AtomicI64 = AtomicI64::new(1_000_000);
/// Each time a capsule woke from a wait: an idle wait or a yield.
static WAKES: AtomicU64 = AtomicU64::new(0);

/// How many times a capsule has woken from a wait, so a proof can count the
/// wakeups of a stretch of time.
pub fn wakes() -> u64 {
    WAKES.load(Ordering::SeqCst)
}

pub fn set_time(ms: i64) {
    NOW_MS.store(ms, Ordering::SeqCst);
}

pub fn advance(ms: i64) {
    NOW_MS.fetch_add(ms, Ordering::SeqCst);
}

pub fn mk_time_millis() -> i64 {
    NOW_MS.load(Ordering::SeqCst)
}

pub fn mk_uptime_ms() -> i64 {
    NOW_MS.load(Ordering::SeqCst)
}

/// An idle wait moves the clock by its length, as a yield moves it by one.
pub fn mk_idle_ms(ms: u64) -> i64 {
    WAKES.fetch_add(1, Ordering::SeqCst);
    advance(ms as i64);
    0
}

pub fn mk_yield() -> i64 {
    WAKES.fetch_add(1, Ordering::SeqCst);
    advance(1);
    0
}

/// The clock is the proof's; a capsule asking to set it is refused.
pub fn mk_time_adjust(_correct_ms: u64) -> i64 {
    -1
}

/// The deadline of libc, on this clock.
#[derive(Clone, Copy)]
pub struct Deadline {
    end_ms: i64,
}

impl Deadline {
    pub fn after_ms(timeout_ms: u64) -> Self {
        let ms = i64::try_from(timeout_ms).unwrap_or(i64::MAX);
        Self { end_ms: mk_uptime_ms().saturating_add(ms) }
    }

    pub fn expired(&self) -> bool {
        mk_uptime_ms() >= self.end_ms
    }
}
