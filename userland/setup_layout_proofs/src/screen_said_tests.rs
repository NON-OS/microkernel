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

//! The line Setup says as each screen comes up (server/screen_said.rs):
//! one per screen, in screen order, naming the screen and its place.

use super::order::{DONE, KEYBOARD, LOCK, MODE, REVIEW};
use super::screen_said::line;

fn said(step: u8) -> String {
    String::from_utf8(line(step).expect("a screen has a line")).unwrap()
}

#[test]
fn each_screen_is_said_by_its_place_and_name() {
    assert_eq!(said(KEYBOARD), "[SETUP] screen 1 of 14: keyboard\n");
    assert_eq!(said(LOCK), "[SETUP] screen 5 of 14: lock\n");
    assert_eq!(said(MODE), "[SETUP] screen 6 of 14: mode\n");
    assert_eq!(said(REVIEW), "[SETUP] screen 14 of 14: review\n");
}

#[test]
fn every_screen_has_a_line_of_its_own_and_done_has_none() {
    let lines: Vec<String> = (0..DONE).map(said).collect();
    for (i, l) in lines.iter().enumerate() {
        assert!(l.starts_with(&format!("[SETUP] screen {} of {}: ", i + 1, DONE)), "{l}");
        assert_eq!(lines.iter().filter(|o| *o == l).count(), 1, "{l} is said for one screen");
    }
    assert!(line(DONE).is_none(), "nothing is said past the last screen");
}
