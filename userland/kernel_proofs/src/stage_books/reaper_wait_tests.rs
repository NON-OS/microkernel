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
//! The stage reaper waits for the installer: init starts the reaper before
//! the desktop services, so the installer is missing when it starts, and a
//! reaper that asked once ended the lane with no kill. The wait is
//! `capsule_stage_reaper/src/appear.rs`, run here on a clock of the test.

use std::cell::Cell;

use super::appear::within;

/// The probe of a service that comes after `absent` asks, on a clock that
/// each idle moves on; the answer, and how many times it was asked.
fn wait(absent: u32, bound_ms: u64) -> (Option<u32>, u32) {
    let (clock, asked) = (Cell::new(0u64), Cell::new(0u32));
    let found = within(
        bound_ms,
        500,
        || clock.get(),
        |ms| clock.set(clock.get() + ms),
        || {
            asked.set(asked.get() + 1);
            (asked.get() > absent).then_some(7)
        },
    );
    (found, asked.get())
}

#[test]
fn an_installer_missing_at_start_is_waited_out() {
    assert_eq!(wait(0, 60_000), (Some(7), 1));
    assert_eq!(wait(1, 60_000), (Some(7), 2));
    assert_eq!(wait(40, 60_000), (Some(7), 41));
}

#[test]
fn only_once_the_bound_passed_is_it_given_up() {
    let (found, asked) = wait(u32::MAX, 60_000);
    assert_eq!(found, None);
    assert_eq!(asked, 121, "asked at 0 and every 500 ms up to 60 s");
}

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/../../{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|_| panic!("{path}"))
}

#[test]
fn the_reaper_waits_for_the_others_then_for_the_installer() {
    let reap = read("userland/capsule_stage_reaper/src/reap.rs");
    let run = &reap[reap.find("pub fn run()").expect("run")..];
    let others = run.find("others_done()").expect("the wait for the others");
    let found = run.find("installer()").expect("the wait for the installer");
    assert!(others < found, "the installer is asked before the others ended");
    assert!(!run.contains("wire::installer()"), "the installer asked once, with no wait");
    let wait = read("userland/capsule_stage_reaper/src/wait.rs");
    assert!(wait.contains("appear::within(APPEAR_MS, POLL_MS, now, idle, wire::installer)"));
}
