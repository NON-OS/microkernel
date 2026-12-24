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
//! A window hidden to the dock and shown again (app_skeleton

//! The app is told when its window gains or loses the keyboard, once per
//! change: a word from the WM that repeats the focus tells it nothing.

use crate::runner::focus_change::focus_change;

#[test]
fn only_a_change_of_focus_is_told() {
    assert_eq!(focus_change(true, Some(false)), Some(false), "lost");
    assert_eq!(focus_change(false, Some(true)), Some(true), "gained");
    assert_eq!(focus_change(true, Some(true)), None, "a word that repeats it");
    assert_eq!(focus_change(false, Some(false)), None);
    assert_eq!(focus_change(true, None), None, "no word");
}

#[test]
fn the_drain_tells_the_app_before_it_records_the_focus() {
    const DRAIN: &str = include_str!("../../../../app_skeleton/src/runner/apply_drain.rs");
    let at = DRAIN.find("focus_change(booted.focused, result.focused)").expect("asked");
    let tell = DRAIN.find("booted.app.focus_changed(has);").expect("told");
    let keep = DRAIN.find("booted.focused = has;").expect("kept");
    assert!(at < tell && tell < keep);
    const APP: &str = include_str!("../../../../app_skeleton/src/app/behavior.rs");
    assert!(APP.contains("fn focus_changed(&mut self, _focused: bool) {}"), "a no-op by default");
}
