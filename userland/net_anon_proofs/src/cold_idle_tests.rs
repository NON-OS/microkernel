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
//! A boot with no network, cold: the loop sleeps until the next directory
//! sweep instead of looking every 200 ms. Over a simulated minute the sweeps
//! fall in the same seconds as before, and the loop wakes a few times
//! between them, not three hundred.

use crate::cold_idle::{wait, COLD_MAX_MS};
use crate::cold_wait_rule::seconds;

/// The serve loop's idle wait (capsule_net_anon server/idle.rs).
const IDLE_MS: u64 = 200;

/// Every second a sweep ran in, and the wakeups, over `secs` with no
/// network: each sweep reaches no authority and waits as `cold_wait` says.
fn cold_minute(secs: u64, lengthened: bool) -> (Vec<u64>, u32) {
    let (mut now_ms, mut retry_after, mut empty) = (0u64, 0u64, 0u32);
    let (mut sweeps, mut wakes) = (Vec::new(), 0u32);
    while now_ms < secs * 1000 {
        let now_s = now_ms / 1000;
        if now_s >= retry_after {
            sweeps.push(now_s);
            empty += 1;
            retry_after = now_s + seconds(empty);
        }
        now_ms += if lengthened { wait(true, now_ms, retry_after, IDLE_MS) } else { IDLE_MS };
        wakes += 1;
    }
    (sweeps, wakes)
}

#[test]
fn a_cold_minute_sweeps_as_before_and_wakes_a_few_times() {
    let (before, woke_before) = cold_minute(60, false);
    let (after, woke_after) = cold_minute(60, true);
    assert_eq!(after, before, "the sweeps keep their seconds");
    assert_eq!(woke_before, 300);
    assert!(woke_after <= 20, "{woke_after} wakeups");
}

#[test]
fn anything_in_flight_keeps_the_short_wait() {
    assert_eq!(wait(false, 1_000, 30, IDLE_MS), IDLE_MS);
    assert_eq!(wait(false, 1_000, 30, 5), 5);
}

#[test]
fn a_sweep_already_due_is_not_slept_past() {
    assert_eq!(wait(true, 30_000, 30, IDLE_MS), IDLE_MS);
    assert_eq!(wait(true, 29_950, 30, IDLE_MS), IDLE_MS);
    assert_eq!(wait(true, 20_000, 30, IDLE_MS), COLD_MAX_MS);
    assert_eq!(wait(true, 27_500, 30, IDLE_MS), 2_500);
}
