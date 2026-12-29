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

//! A title bar dragged to an edge of the display and let go there puts the
//! window on that side; let go inside, or after a press that never moved,
//! it stays a move. The pointer is read in the frame of the press, as the
//! router gives it (capsule_input_router state/press.rs local).

use super::super::super::desk::event;
use super::super::super::drag::{self, DragState, PointerAction};
use super::super::super::snap_rule::Side;
use super::rig::{press, H, W};
use crate::input::InputKind;

const DISPLAY: (u32, u32) = (1920, 1080);

/// A drag from the title bar at (300, 25) of the window at (100, 100), let
/// go at `(x, y)` in the frame of the press.
fn let_go(x: i32, y: i32) -> PointerAction {
    let mut s = DragState::new();
    press(&mut s, 300, 25);
    let step = event(InputKind::PointerAbs, x, y);
    drag::handle(&mut s, (W, H), (100, 100), false, &step);
    s.display = Some(DISPLAY);
    drag::handle(&mut s, (W, H), (100, 100), false, &event(InputKind::ButtonUp, x, y))
}

fn snapped(a: PointerAction) -> Option<Side> {
    match a {
        PointerAction::Snap(side) => Some(side),
        _ => None,
    }
}

#[test]
fn let_go_at_the_left_or_right_edge_takes_that_half() {
    assert_eq!(snapped(let_go(-100, 400)), Some(Side::Left), "screen x 0");
    assert_eq!(snapped(let_go(1819, 400)), Some(Side::Right), "screen x 1919");
}

#[test]
fn let_go_under_the_menubar_is_full_screen() {
    assert_eq!(snapped(let_go(500, -80)), Some(Side::Full), "screen y 20");
}

#[test]
fn let_go_inside_is_a_move_and_no_side() {
    assert_eq!(snapped(let_go(600, 300)), None);
    assert_eq!(snapped(let_go(-97, 400)), None, "screen x 3, past the edge band");
}

#[test]
fn a_press_at_the_edge_that_never_moved_is_no_side() {
    let mut s = DragState::new();
    // The title bar pressed under the pointer at screen x 1919.
    let at = (1919 - 300, 400);
    drag::handle(&mut s, (W, H), at, false, &event(InputKind::ButtonDown, 300, 25));
    assert!(s.active, "a press on the title bar");
    s.display = Some(DISPLAY);
    let up = drag::handle(&mut s, (W, H), at, false, &event(InputKind::ButtonUp, 300, 25));
    assert_eq!(snapped(up), None, "a click on a title bar at the edge is a click");
}

#[test]
fn a_resize_let_go_at_the_edge_is_still_a_resize() {
    let mut s = DragState::new();
    drag::handle(&mut s, (W, H), (100, 100), false, &event(InputKind::ButtonDown, 0, 200));
    s.display = Some(DISPLAY);
    let up =
        drag::handle(&mut s, (W, H), (100, 100), false, &event(InputKind::ButtonUp, -100, 200));
    assert_eq!(snapped(up), None);
}
