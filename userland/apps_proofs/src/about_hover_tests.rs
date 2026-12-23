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

//! The rail of About: the leave of the input router names nothing, and a
//! release repaints what may have been held.

use nonos_app_skeleton::EventOutcome::{Idle, Repaint};
use nonos_app_skeleton::InputKind::{ButtonDown, ButtonUp, PointerAbs};

use crate::about_nav_tests::{feed, points, window};

#[test]
fn the_leave_names_nothing() {
    let mut s = window();
    feed(&mut s, PointerAbs, points(2)[4]);
    assert!(s.hover.is_some());
    assert!(feed(&mut s, PointerAbs, (-1, -1)) == Some(Repaint));
    assert!(s.hover.is_none() && s.pointer.position().is_none());
    assert!(feed(&mut s, PointerAbs, (-1, -1)) == Some(Idle));
}

#[test]
fn a_release_over_an_entry_repaints_and_a_press_is_not_a_move() {
    let (mut s, at) = (window(), points(1)[4]);
    feed(&mut s, PointerAbs, at);
    assert!(feed(&mut s, ButtonUp, at) == Some(Repaint));
    assert!(feed(&mut s, ButtonDown, at).is_none());
}
