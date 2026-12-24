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

//! A touchpad click held with no touch report for SILENT_MS is let go, and
//! not a tick sooner; a pad that keeps reporting, a still finger's repeats
//! included, keeps it; nothing held is nothing let go; the release is said
//! once in plain words and posts button 1 up.

use nonos_libc::{take_debug, take_events, INPUT_KIND_BUTTON_UP};

use super::driven::bound;
use super::fixture::of_kind;
use crate::input::pad_tick;
use crate::state::quiet::SILENT_MS;
use crate::state::PadQuiet;

#[test]
fn a_held_click_unheard_is_let_go_at_the_silence_and_not_before() {
    let mut q = PadQuiet::default();
    q.heard();
    assert!(!q.due(1000, true), "the tick that hears the report");
    for now in (1001..1000 + SILENT_MS).step_by(16) {
        assert!(!q.due(now, true), "let go at {now}");
    }
    assert!(q.due(1000 + SILENT_MS, true));
}

#[test]
fn a_pad_that_keeps_reporting_keeps_its_click() {
    let mut q = PadQuiet::default();
    for now in (0..5000).step_by(10) {
        q.heard();
        assert!(!q.due(now, true), "let go at {now}");
    }
}

#[test]
fn no_click_held_is_nothing_let_go_and_a_press_counts_from_its_own_start() {
    let mut q = PadQuiet::default();
    assert!(!q.due(0, false));
    assert!(!q.due(100 * SILENT_MS, false));
    // A press that begins long after, with its report: its silence counts
    // from that report, not from the passes with nothing held.
    let start = 100 * SILENT_MS;
    q.heard();
    assert!(!q.due(start + 1, true));
    assert!(!q.due(start + SILENT_MS, true));
    assert!(q.due(start + 1 + SILENT_MS, true));
}

#[test]
fn the_serving_pass_lets_the_click_go_once_and_says_so() {
    let (_rig, mut state) = bound();
    state.gesture.was_button = true;
    let _ = take_debug();
    pad_tick(&mut state, 0);
    pad_tick(&mut state, SILENT_MS);
    let ups = of_kind(&take_events(), INPUT_KIND_BUTTON_UP);
    assert_eq!(ups.iter().map(|e| e.code).collect::<Vec<_>>(), vec![1], "button 1 let up");
    assert!(!state.gesture.was_button, "the gesture let go");
    let said =
        take_debug().iter().filter(|l| l.contains("went silent with its click held")).count();
    assert_eq!(said, 1);
    pad_tick(&mut state, 10 * SILENT_MS);
    assert!(of_kind(&take_events(), INPUT_KIND_BUTTON_UP).is_empty(), "let go twice");
}
