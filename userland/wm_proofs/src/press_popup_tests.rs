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

//! A press on a popup (a menu item) is the popup's alone (focus/press.rs): the
//! stack and the keyboard stay as they are, so nothing need be told the
//! compositor; either a focus change or a raise is a restack.

use crate::focus::press::Pressed;
use crate::focus::{press_focus, FocusModel};
use crate::geometry::Rect;
use crate::window::{Kind, Visibility, Window, WindowTable};
use crate::z_order::ZStack;

#[test]
fn a_press_on_a_popup_moves_nothing() {
    let mut t = WindowTable::new();
    for (window_id, parent, z) in [(1, 0, 1), (2, 1, 2)] {
        let rect = Rect { x: 0, y: 0, width: 100, height: 100 };
        let (kind, visibility) = (Kind::Normal, Visibility::Visible);
        let w = Window {
            owner_pid: 7,
            window_id,
            rect,
            kind,
            visibility,
            z,
            in_use: true,
            full_screen: false,
            parent,
            grab: true,
        };
        t.insert(w).unwrap();
    }
    let (mut z, mut focus) = (ZStack::new(), FocusModel::new());
    let pressed = press_focus(&mut t, &mut z, &mut focus, 7, 2).unwrap();
    assert_eq!(pressed, Pressed { focus_changed: false, raised: false });
    assert!(!pressed.restacked());
    assert_eq!(t.find(7, 2).unwrap().z, 2, "kept its z");
}

#[test]
fn a_focus_change_or_a_raise_is_a_restack() {
    for (focus_changed, raised) in [(true, false), (false, true), (true, true)] {
        assert!(Pressed { focus_changed, raised }.restacked());
    }
}
