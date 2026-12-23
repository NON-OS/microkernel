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

//! The popups over a window (window/table/subtree.rs): found parents first
//! and only the owner's, told apart from the windows they are not over, and
//! taken out topmost first when the window closes, however small the list
//! the caller keeps of them.

use crate::window::{Visibility, Window, WindowTable};

fn window(owner_pid: u32, window_id: u32, parent: u32) -> Window {
    Window {
        owner_pid,
        window_id,
        visibility: Visibility::Visible,
        in_use: true,
        parent,
        ..Window::default()
    }
}

/// App 7: window 1, its menu 2, the menu's submenu 3, a tooltip 4 over the
/// window, and a second window 5. App 9: window 1 and its menu 3, the same
/// ids as app 7's.
fn desk() -> WindowTable {
    let mut t = WindowTable::new();
    for (pid, id, parent) in
        [(7, 1, 0), (7, 2, 1), (7, 3, 2), (7, 4, 1), (7, 5, 0), (9, 1, 0), (9, 3, 1)]
    {
        t.insert(window(pid, id, parent)).unwrap();
    }
    t
}

#[test]
fn the_popups_of_a_window_are_the_owners_parents_first() {
    let t = desk();
    let mut out = [0u32; 3];
    let n = t.subtree(7, 1, &mut out);
    assert_eq!(n, 3, "a list just long enough is filled");
    let mut found = out.to_vec();
    found.sort_unstable();
    assert_eq!(found, [2, 3, 4], "not window 5, not app 9's menu 3");
    let at = |id| out.iter().position(|&w| w == id).unwrap();
    assert!(at(2) < at(3), "the menu before its submenu");
    let mut short = [0u32; 2];
    assert_eq!(t.subtree(7, 1, &mut short), 2, "a list too short holds what fits");
    let mut nine = [0u32; 4];
    assert_eq!(t.subtree(9, 1, &mut nine), 1);
    assert_eq!(nine[0], 3);
}

#[test]
fn within_holds_a_window_and_its_popups_only() {
    let mut t = desk();
    assert!(t.within(7, 1, 1) && t.within(7, 1, 2) && t.within(7, 1, 3) && t.within(7, 1, 4));
    assert!(!t.within(7, 2, 4), "the tooltip is over the window, not the menu");
    assert!(!t.within(7, 1, 5), "another window");
    assert!(!t.within(7, 1, 77), "a window not open");
    // Two popups over each other, opened over no window: no walk ends at 1.
    t.insert(window(7, 6, 8)).unwrap();
    t.insert(window(7, 8, 6)).unwrap();
    assert!(!t.within(7, 1, 6));
}

#[test]
fn closing_a_window_takes_its_popups_topmost_first() {
    let mut t = desk();
    let mut out = [0u32; 4];
    let n = t.remove_popups(7, 1, true, &mut out);
    assert_eq!(n, 3, "a window that is no popup stays for its own close");
    let at = |id| out[..n].iter().position(|&w| w == id).unwrap();
    assert!(at(3) < at(2), "the submenu before its menu");
    assert!(t.find(7, 1).is_some() && t.find(7, 5).is_some() && t.find(9, 3).is_some());
    for id in [2, 3, 4] {
        assert!(t.find(7, id).is_none(), "popup {id} left open");
    }
}

#[test]
fn a_popup_goes_with_itself_only_when_asked() {
    let mut t = desk();
    let mut out = [0u32; 4];
    assert_eq!(t.remove_popups(7, 2, false, &mut out), 1, "its submenu");
    assert!(t.find(7, 2).is_some(), "the menu stays");
    assert_eq!(t.remove_popups(7, 2, true, &mut out), 1, "now the menu");
    assert!(t.find(7, 2).is_none());
}

#[test]
fn every_popup_goes_however_short_the_list_of_them() {
    let mut t = desk();
    let mut out = [0u32; 1];
    assert_eq!(t.remove_popups(7, 1, false, &mut out), 1, "one told");
    for id in [2, 3, 4] {
        assert!(t.find(7, id).is_none(), "popup {id} left open");
    }
}
