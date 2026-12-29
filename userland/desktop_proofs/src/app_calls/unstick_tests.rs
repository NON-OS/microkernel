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

//! A window whose present held its buffer with no release for `HELD_MS`
//! asks for a new binding, at most once every `EVERY_MS`, from its frame
//! loop. With two buffers and a compositor that dropped the present, the
//! window otherwise painted nothing until its next binding came by chance.

use super::unstick_rule::{Unstick, EVERY_MS, HELD_MS};

const RUNNER: &str = "../../../app_skeleton/src/runner/";

fn src(path: &str) -> String {
    let at = format!("{}/src/app_calls/{RUNNER}{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&at).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn a_buffer_held_for_long_asks_for_a_new_binding_once_in_a_while() {
    assert_eq!((HELD_MS, EVERY_MS), (3_000, 5_000));
    let mut u = Unstick::default();
    assert!(!u.due(true, 1_000), "held from now on");
    assert!(!u.due(true, 1_000 + HELD_MS - 1));
    assert!(u.due(true, 1_000 + HELD_MS), "held long enough");
    let asked = 1_000 + HELD_MS;
    assert!(!u.due(true, asked + 1), "asked a moment ago");
    assert!(!u.due(true, asked + EVERY_MS - 1));
    assert!(u.due(true, asked + EVERY_MS), "still held, asked once more");
}

#[test]
fn a_release_starts_the_wait_afresh_and_nothing_held_asks_nothing() {
    let mut u = Unstick::default();
    assert!(!u.due(true, 0));
    assert!(!u.due(false, HELD_MS - 1), "released in time");
    assert!(!u.due(true, HELD_MS), "held anew from here");
    assert!(!u.due(true, 2 * HELD_MS - 1));
    assert!(u.due(true, 2 * HELD_MS));
    let mut idle = Unstick::default();
    for now in (0..10 * EVERY_MS).step_by(500) {
        assert!(!idle.due(false, now), "nothing held at {now}");
    }
}

#[test]
fn the_frame_loop_asks_with_the_chain_held_and_a_fresh_surface() {
    assert!(src("frame_loop.rs").contains("super::unstick::unstick(booted, peers, request_id);"));
    let unstick = src("unstick.rs");
    assert!(unstick.contains("booted.unstick.due(booted.binding.swap.held(), mk_uptime_ms())"));
    assert!(
        unstick.contains("let fresh = reopen(booted, peers, request_id, placement, maximized);")
    );
    assert!(unstick.contains("crate::log_line::Line::new(b\"APP-REBIND\")"));
}
