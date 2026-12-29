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
//! A request that held the window manager past the wait of the input router
//! is said at the first, the eighth and the sixty-fourth, and at no other;
//! the bound is that wait, and the run loop times every request with its
//! focus notices.

#[path = "../../capsule_wm/src/server/runner/held_long.rs"]
mod held_long;

use held_long::{held_long, said_at, ROUTER_WAITS_MS};

const RUN: &str = include_str!("../../capsule_wm/src/server/runner/run.rs");
const ROUTER_CALL: &str = include_str!("../../capsule_input_router/src/clients/wire/call.rs");

#[test]
fn the_bound_is_the_wait_of_the_router() {
    let want = format!("GUI_CALL_TIMEOUT_MS: u64 = {ROUTER_WAITS_MS};");
    assert!(ROUTER_CALL.contains(&want), "the router waits {ROUTER_WAITS_MS} ms");
    assert!(!held_long(ROUTER_WAITS_MS - 1));
    assert!(held_long(ROUTER_WAITS_MS));
}

#[test]
fn a_few_lines_a_boot_at_most() {
    let said: Vec<u32> = (0..=100_000).filter(|&n| said_at(n)).collect();
    assert_eq!(said, [1, 8, 64]);
}

#[test]
fn each_request_is_timed_with_its_focus_notices() {
    let started = RUN.find("mk_uptime_ms())").expect("the start");
    let dispatch = RUN[started..].find("dispatch(&mut ctx").expect("the request") + started;
    let told = RUN[dispatch..].find("tell_if_moved(").expect("the notices") + dispatch;
    let said = RUN[told..].find("say_if_held(op, sender_pid,").expect("the line") + told;
    assert!(started < dispatch && dispatch < told && told < said);
}
