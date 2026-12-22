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

//! A press closes the menus it falls outside (focus/dismiss.rs): every popup
//! that closes on a press outside it, unless the press is on it or on a
//! popup over it; a tooltip that does not, a window, and another owner's
//! menu of the same id are not taken for it.

use crate::focus::closed_by_press;
use crate::geometry::Rect;
use crate::window::{Kind, Visibility, Window, WindowTable};

fn window(owner_pid: u32, window_id: u32, parent: u32, grab: bool) -> Window {
    Window {
        owner_pid,
        window_id,
        rect: Rect { x: 0, y: 0, width: 100, height: 100 },
        kind: Kind::Normal,
        visibility: Visibility::Visible,
        z: window_id,
        in_use: true,
        full_screen: false,
        parent,
        grab,
    }
}

/// App 7: window 1, its menu 2, the menu's submenu 3, a tooltip 4 over the
/// window that does not grab. App 9: window 1 and its menu 3.
fn desk() -> WindowTable {
    let mut t = WindowTable::new();
    let all = [(7, 1, 0, false), (7, 2, 1, true), (7, 3, 2, true), (7, 4, 1, false)];
    for (pid, id, parent, grab) in all.into_iter().chain([(9, 1, 0, false), (9, 3, 1, true)]) {
        t.insert(window(pid, id, parent, grab)).unwrap();
    }
    t
}

fn closed(pressed: Option<(u32, u32)>) -> Vec<(u32, u32)> {
    let mut out = [(0, 0); 8];
    let n = closed_by_press(&desk(), pressed, &mut out);
    let mut v = out[..n].to_vec();
    v.sort_unstable();
    v
}

#[test]
fn a_press_on_no_window_closes_every_menu_and_no_tooltip() {
    assert_eq!(closed(None), [(7, 2), (7, 3), (9, 3)]);
}

#[test]
fn a_press_in_a_submenu_keeps_it_and_its_menu_open() {
    assert_eq!(closed(Some((7, 3))), [(9, 3)]);
    assert_eq!(closed(Some((7, 2))), [(7, 3), (9, 3)], "the menu closes the submenu over it");
    assert_eq!(closed(Some((7, 1))), [(7, 2), (7, 3), (9, 3)], "its window closes both");
}

#[test]
fn another_owners_window_of_the_same_id_is_outside() {
    assert_eq!(closed(Some((9, 3))), [(7, 2), (7, 3)]);
    assert_eq!(closed(Some((9, 2))), [(7, 2), (7, 3), (9, 3)], "9 has no window 2");
}

#[test]
fn no_more_are_named_than_out_holds() {
    let mut out = [(0, 0); 2];
    assert_eq!(closed_by_press(&desk(), None, &mut out), 2);
    assert_eq!(closed_by_press(&desk(), None, &mut []), 0);
}
