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

//! A program that stopped answering its focused window: marked once, the
//! keyboard back to the window before, its keys dropped and never handed to
//! that one, and the mark gone when it answers again.

use crate::hang::{stopped, Hangs, Marked, Route, Seen, Win, HANG_MS, MARKED_MAX};

const SETTINGS: Win = (78, 1);
const TERMINAL: Win = (60, 7);

fn seen(win: Win, answered_ms: u64, waiting_since_ms: Option<u64>) -> Seen {
    Seen { win, answered_ms, waiting_since_ms }
}

#[test]
fn a_program_is_hung_only_with_input_waiting_past_the_bound() {
    assert_eq!(HANG_MS, 5_000);
    let s = seen(SETTINGS, 1_000, Some(2_000));
    assert!(!stopped(&s, 2_000 + HANG_MS - 1));
    assert!(stopped(&s, 2_000 + HANG_MS), "from the later of the input and the answer");
    assert!(!stopped(&seen(SETTINGS, 1_000, None), u64::MAX), "nothing waits: idle, not hung");
    let answered_after = seen(SETTINGS, 9_000, Some(2_000));
    assert!(!stopped(&answered_after, 9_000 + HANG_MS - 1));
}

#[test]
fn a_hung_window_is_marked_once_and_the_keyboard_goes_back() {
    let mut h = Hangs::new();
    let s = seen(SETTINGS, 0, Some(100));
    assert_eq!(h.look(&s, Some(TERMINAL), 100 + HANG_MS - 1), None);
    let marked = h.look(&s, Some(TERMINAL), 100 + HANG_MS);
    assert_eq!(marked, Some(Marked { hung: SETTINGS, focus_to: Some(TERMINAL) }));
    assert_eq!(h.look(&s, Some(TERMINAL), 60_000), None, "said once");
    assert!(h.is_marked(SETTINGS) && !h.is_marked(TERMINAL));
}

#[test]
fn keys_for_the_hung_window_are_dropped_not_handed_on() {
    let mut h = Hangs::new();
    h.look(&seen(SETTINGS, 0, Some(0)), Some(TERMINAL), HANG_MS);
    assert_eq!(h.route(SETTINGS), Route::Drop);
    assert_eq!(h.route(TERMINAL), Route::Deliver, "keys typed to the terminal reach it");
}

#[test]
fn a_program_that_answers_again_loses_its_mark() {
    let mut h = Hangs::new();
    h.look(&seen(SETTINGS, 0, Some(0)), None, HANG_MS);
    assert!(h.answered(SETTINGS));
    assert!(!h.answered(SETTINGS), "no mark left to end");
    assert_eq!(h.route(SETTINGS), Route::Deliver);
    let again = h.look(&seen(SETTINGS, 10_000, Some(10_000)), None, 10_000 + HANG_MS);
    assert!(again.is_some(), "a second hang is said again");
}

#[test]
fn the_keyboard_never_goes_back_to_itself_or_another_hung_window() {
    let mut h = Hangs::new();
    let to_self = h.look(&seen(SETTINGS, 0, Some(0)), Some(SETTINGS), HANG_MS);
    assert_eq!(to_self.map(|m| m.focus_to), Some(None));
    let to_hung = h.look(&seen(TERMINAL, 0, Some(0)), Some(SETTINGS), HANG_MS);
    assert_eq!(to_hung.map(|m| m.focus_to), Some(None));
}

#[test]
fn a_full_table_gives_way_oldest_first() {
    let mut h = Hangs::new();
    for pid in 0..=MARKED_MAX as u32 {
        h.look(&seen((pid, 0), 0, Some(0)), None, HANG_MS);
    }
    assert!(!h.is_marked((0, 0)), "the oldest mark gave way");
    assert!(h.is_marked((MARKED_MAX as u32, 0)));
}
