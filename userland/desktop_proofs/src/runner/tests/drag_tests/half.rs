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

//! A window on a half of the screen, as the window manager opens one, is
//! dragged by its title bar like any other: Calculator at 7,65, 956 by
//! 1008, at scale 1.25 (quarters 5) on 1920x1080, the pointer pressed at
//! 407,99 on the screen, which is 400,34 in the window.

use super::super::super::desk::event;
use super::super::super::drag::{handle_at, DragState, PointerAction};
use crate::input::InputKind;
use nonos_toolkit::decorations::{edges_at, hit_test_at, DecorationHit};

const SIZE: (u32, u32) = (956, 1008);
const AT: (u32, u32) = (7, 65);
const QUARTERS: u32 = 5;

#[test]
fn the_press_lands_on_the_title_bar_and_no_edge() {
    assert_eq!(hit_test_at(SIZE.0, SIZE.1, false, 400, 34, QUARTERS), DecorationHit::Titlebar);
    assert!(!edges_at(SIZE.0, SIZE.1, false, 400, 34, QUARTERS).any());
}

#[test]
fn a_window_on_a_half_moves_by_the_pointer() {
    let mut s = DragState::new();
    let down = handle_at(&mut s, SIZE, AT, false, &event(InputKind::ButtonDown, 400, 34), QUARTERS);
    assert!(matches!(down, PointerAction::None));
    assert!(s.active, "the press on the title bar begins a drag");
    let a = handle_at(&mut s, SIZE, AT, false, &event(InputKind::PointerAbs, 425, 46), QUARTERS);
    assert!(matches!(a, PointerAction::MoveTo(32, 77)), "25 right and 12 down");
    let a = handle_at(&mut s, SIZE, AT, false, &event(InputKind::PointerAbs, 200, 134), QUARTERS);
    assert!(
        matches!(a, PointerAction::MoveTo(0, 165)),
        "left is held at the screen edge, down is not"
    );
}

/// The maximize control the row presses once the drag is done: 870,35 in
/// the window, which the drag of 200 right puts at 1077,100 on the screen.
#[test]
fn the_maximize_control_is_where_the_row_presses_it() {
    assert_eq!(
        hit_test_at(SIZE.0, SIZE.1, false, 870, 35, QUARTERS),
        DecorationHit::MaximizeButton
    );
}
