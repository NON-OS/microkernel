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

//! How often the toolchain list asks for a pass (src/fs/toolchains/keep_rule.rs):
//! the first at once, each later one after a wait that doubles up to its
//! bound, and none past the last, however often vfs asks.

use super::keep_rule::{may_ask, wait_after, FIRST_MS, MOST_MS, TRIES};

#[test]
fn the_first_pass_is_asked_at_once() {
    assert!(may_ask(0, 0, 0));
    assert!(may_ask(0, u64::MAX, 0));
}

#[test]
fn the_wait_doubles_and_stops_at_its_bound() {
    let waits: Vec<u64> = (1..=9).map(wait_after).collect();
    assert_eq!(waits, [1_000, 2_000, 4_000, 8_000, 16_000, 32_000, 64_000, 64_000, 64_000]);
    assert_eq!(wait_after(0), FIRST_MS);
    assert_eq!(wait_after(u32::MAX), MOST_MS);
}

#[test]
fn a_pass_is_asked_only_once_its_wait_is_over() {
    assert!(!may_ask(1, 5_000, 5_999));
    assert!(may_ask(1, 5_000, 6_000));
    assert!(!may_ask(3, 5_000, 8_999));
    assert!(may_ask(3, 5_000, 9_000));
    assert!(!may_ask(1, u64::MAX, u64::MAX), "a wait past u64 is never over");
}

/// A caller asking every millisecond of a long boot gets `TRIES` passes.
#[test]
fn a_boot_gets_at_most_tries_passes() {
    let (mut tries, mut last) = (0u32, 0u64);
    for now in 0..3_600_000u64 {
        if may_ask(tries, last, now) {
            tries += 1;
            last = now;
        }
    }
    assert_eq!(tries, TRIES);
    assert!(!may_ask(TRIES, 0, u64::MAX));
}
