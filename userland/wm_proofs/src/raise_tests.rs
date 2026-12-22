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

//! A raise and the chain the compositor is told after it (z_order/raise.rs):
//! a window only its own popups sit over is already on top; another window
//! of its owner over it, or one level with it, is not and is not; and the
//! chain names the window then each popup over it, bottom first, as many as
//! the caller holds.

use crate::geometry::Rect;
use crate::window::{Kind, Visibility, Window, WindowTable};
use crate::z_order::{chain, raise, ZStack};

/// (owner, id, parent, z).
fn desk(extra: &[(u32, u32, u32, u32)]) -> WindowTable {
    let mut t = WindowTable::new();
    let base = [(7, 1, 0, 3), (7, 2, 1, 5), (7, 3, 2, 4), (9, 1, 0, 2)];
    for &(owner_pid, window_id, parent, z) in base.iter().chain(extra) {
        let rect = Rect { x: 0, y: 0, width: 100, height: 100 };
        let (kind, visibility) = (Kind::Normal, Visibility::Visible);
        let w = Window {
            owner_pid,
            window_id,
            rect,
            kind,
            visibility,
            z,
            in_use: true,
            full_screen: false,
            parent,
            grab: false,
        };
        t.insert(w).unwrap();
    }
    t
}

/// A stack past every z the desk was given.
fn stack() -> ZStack {
    let mut z = ZStack::new();
    for _ in 0..10 {
        z.allocate();
    }
    z
}

fn z_of(t: &WindowTable, id: u32) -> u32 {
    t.find(7, id).unwrap().z
}

#[test]
fn a_window_only_its_own_popups_sit_over_is_already_on_top() {
    let mut t = desk(&[]);
    assert_eq!(raise(&mut t, &mut stack(), 7, 1), Some(false));
    assert_eq!(raise(&mut t, &mut stack(), 7, 3), Some(false), "asked through its popup");
    assert_eq!(z_of(&t, 1), 3, "kept its z");
    let mut t = desk(&[(9, 2, 0, 3)]);
    assert_eq!(raise(&mut t, &mut stack(), 7, 1), Some(false), "level with it is not over it");
    assert_eq!(raise(&mut t, &mut stack(), 7, 9), None, "no such window");
}

#[test]
fn another_window_of_its_owner_over_it_is_raised_past_with_the_popups() {
    let mut t = desk(&[(7, 4, 0, 6)]);
    assert_eq!(raise(&mut t, &mut stack(), 7, 2), Some(true));
    let (w, sub, menu) = (z_of(&t, 1), z_of(&t, 3), z_of(&t, 2));
    assert!(w > 6 && w < sub && sub < menu, "the window, then its popups in their order");
}

#[test]
fn the_chain_is_the_window_then_its_popups_bottom_first() {
    let t = desk(&[]);
    let mut out = [0u32; 4];
    assert_eq!(chain(&t, 7, 2, &mut out), 3);
    assert_eq!(out[..3], [1, 3, 2]);
    let mut two = [0u32; 2];
    assert_eq!(chain(&t, 7, 1, &mut two), 2);
    assert_eq!(two, [1, 3], "as many as the caller holds");
    assert_eq!(chain(&t, 7, 9, &mut out), 0);
}
