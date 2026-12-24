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
//! A boot with no network: the serve loop asks for a lease every two
//! seconds, not every 400 ms, and the turn that finds one dials, after which
//! the wait is the usual one. Driven as the loop and `connect_tick` drive it.

#[path = "../../capsule_net_nym/src/server/offline_wait.rs"]
mod offline_wait;

use offline_wait::{wait, OFFLINE_MS};

/// The serve loop's idle wait (capsule_net_nym server/runner.rs).
const IDLE_MS: u64 = 400;

/// The wakeups before `lease_at`, and when the gateway was dialled, over
/// `secs` with a lease from `lease_at` on.
fn run(secs: u64, lease_at: u64) -> (u32, Option<u64>) {
    let (mut now, mut offline, mut woke) = (0u64, false, 0u32);
    let mut dialled = None;
    while now < secs * 1000 {
        now += wait(offline, IDLE_MS);
        // connect_tick: no lease is offline; a lease is dialled at once.
        offline = now < lease_at;
        if offline {
            woke += 1;
        } else if dialled.is_none() {
            dialled = Some(now);
        }
    }
    (woke, dialled)
}

#[test]
fn a_minute_offline_asks_every_two_seconds() {
    let (woke, dialled) = run(60, u64::MAX);
    assert_eq!(dialled, None);
    assert!(woke <= 31, "{woke} wakeups; at 400 ms it was 150");
}

#[test]
fn a_lease_is_dialled_within_two_seconds_of_coming() {
    for lease_at in [1_000, 7_300, 30_001, 45_999] {
        let (_, dialled) = run(60, lease_at);
        let at = dialled.expect("dialled");
        assert!(at >= lease_at && at - lease_at <= OFFLINE_MS, "lease {lease_at}, dial {at}");
    }
}

#[test]
fn online_the_wait_is_the_usual_one() {
    assert_eq!(wait(false, IDLE_MS), IDLE_MS);
    assert_eq!(wait(false, 3), 3);
    assert_eq!(wait(true, IDLE_MS), OFFLINE_MS);
}
