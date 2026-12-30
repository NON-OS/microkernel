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

//! A window whose frames go unshown reads none of its input meanwhile; past
//! `UNSHOWN_MS` it says so once, with why its last frame was not shown,
//! and again only after a frame was shown between.

use super::unshown_rule::{last, note, Unshown, Why, UNSHOWN_MS};

const RUNNER: &str = "../../../app_skeleton/src/runner/";

fn src(path: &str) -> String {
    let at = format!("{}/src/app_calls/{RUNNER}{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&at).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn frames_unshown_for_long_are_said_once() {
    assert_eq!(UNSHOWN_MS, 5_000);
    let mut u = Unshown::default();
    assert!(!u.due(false, 1_000), "unshown from now on");
    assert!(!u.due(false, 1_000 + UNSHOWN_MS - 1));
    assert!(u.due(false, 1_000 + UNSHOWN_MS), "unshown long enough");
    for now in (1_000 + UNSHOWN_MS + 1..1_000 + 10 * UNSHOWN_MS).step_by(700) {
        assert!(!u.due(false, now), "said already, at {now}");
    }
}

#[test]
fn a_frame_shown_starts_the_wait_afresh() {
    let mut u = Unshown::default();
    assert!(!u.due(false, 0));
    assert!(u.due(false, UNSHOWN_MS));
    assert!(!u.due(true, UNSHOWN_MS + 1), "shown");
    assert!(!u.due(false, UNSHOWN_MS + 2), "unshown anew from here");
    assert!(!u.due(false, 2 * UNSHOWN_MS + 1));
    assert!(u.due(false, 2 * UNSHOWN_MS + 2), "said once more");
    let mut read = Unshown::default();
    for now in (0..10 * UNSHOWN_MS).step_by(500) {
        assert!(!read.due(true, now), "input read at {now}");
    }
}

#[test]
fn each_reason_is_kept_and_said_apart() {
    for why in [Why::NoBuffer, Why::NoAnswer, Why::Refused] {
        note(why);
        assert_eq!(last(), Some(why));
    }
    let words = [Why::NoBuffer, Why::NoAnswer, Why::Refused].map(Why::words);
    assert!(words[0] != words[1] && words[1] != words[2] && words[0] != words[2]);
}

#[test]
fn every_frame_not_shown_keeps_its_reason_and_the_loop_says_it() {
    assert!(src("frame_loop.rs").contains("super::unshown::unshown(booted);"));
    let paint = src("paint_frame.rs");
    assert_eq!(paint.matches("note(Why::NoBuffer);").count(), 2, "both whole paints");
    let present = src("present_frame.rs");
    assert!(present.contains("note(if e == NO_ANSWER { Why::NoAnswer } else { Why::Refused });"));
    for p in ["paint_hover.rs", "paint_partial.rs"] {
        assert!(src(p).contains("note(super::unshown_rule::Why::NoBuffer);"), "{p}");
    }
    assert!(src("unshown.rs").contains("waits_for_frame(booted.primed, booted.minimized)"));
}
