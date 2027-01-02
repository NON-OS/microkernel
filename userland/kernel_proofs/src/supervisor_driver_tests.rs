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

//! The driver of the keyboard of an Apple Mac is started again when it ends:
//! a few times in a row, then no more, and the census row says so. Every
//! other driver is left alone.

use crate::lifecycle_state::CapsuleState;
use crate::watch_rule::{next, Next};

const PLAN: &str = include_str!("../../../src/userspace/init/spawn_plan/drivers_input.rs");
const WATCH: &str = include_str!("../../../src/userspace/init/supervisor/watch.rs");
const ROW: &str = include_str!("../../../src/arch/apple_keyboard.rs");

/// The limit as the spawn plan has it.
fn limit() -> u32 {
    let at = PLAN.split_once("const APPLE_HID_RESTARTS: u32 = ").expect("the limit").1;
    at.split_once(';').expect("its end").0.parse().expect("a count")
}

/// How often a driver that ends `runs_ms` after each start is started, and
/// what init does in the end.
fn starts(runs_ms: u64, seconds: u64) -> (u32, Next) {
    let s = CapsuleState::new();
    s.set_max_restarts(limit());
    let (mut ends_at, mut seen, mut starts) = (10_000 + runs_ms, 0, 0);
    let mut last = Next::Leave;
    for now in (10_000..10_000 + seconds * 1_000).step_by(1_000) {
        if now < ends_at {
            continue;
        }
        if seen == 0 {
            seen = now;
            s.forgive_if_ran_well(now);
        }
        let spent = s.restart_count() >= s.max_restarts();
        last = next(false, true, s.should_respawn(now), spent, now - seen);
        if last == Next::Restart {
            s.record_exit(now);
            (ends_at, seen, starts) = (now + runs_ms, 0, starts + 1);
        }
    }
    (starts, last)
}

#[test]
fn a_driver_that_keeps_ending_is_started_a_few_times_and_then_stays_ended() {
    assert!((1..=3).contains(&limit()));
    for runs_ms in [1, 500, 3_000] {
        assert_eq!(starts(runs_ms, 3_600), (limit(), Next::GiveUp), "ends after {runs_ms} ms");
    }
}

#[test]
fn the_one_driver_watched_is_that_of_the_apple_keyboard_with_its_limit() {
    let at = |text: &str, what: &str| text.find(what).unwrap_or_else(|| panic!("{what} is gone"));
    assert_eq!(PLAN.matches("watch_driver(").count(), 1);
    assert!(at(PLAN, "if c::shared_state().generation() != 0") < at(PLAN, "watch_driver("));
    assert!(PLAN.contains("let n = APPLE_HID_RESTARTS;"));
    let from = &WATCH[at(WATCH, "pub(crate) fn watch_driver(")..];
    assert!(at(from, "set_max_restarts(restarts);") < at(from, "add(prefix, name"));
}

#[test]
fn the_row_says_it_once_mtp_itself_has_nothing_to_say() {
    assert!(ROW.contains("gave_up(shared_state).then_some(DRIVER_ENDED)"));
    assert!(ROW.contains("keyboard_waits_for().or_else(ended)"));
    assert!(WATCH.contains("w.gave_up && w.state_fn as usize == state_fn as usize"));
}

#[test]
fn a_driver_that_never_read_is_told_last() {
    assert!(ROW.contains("unread().then_some(DRIVER_UNREAD)"));
    assert!(ROW.contains("keyboard_waits_for().or_else(ended).or_else(waits)"));
}
