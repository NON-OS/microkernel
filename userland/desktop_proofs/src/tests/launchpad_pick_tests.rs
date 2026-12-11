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
//! The Launchpad from the keyboard: the arrows move a selection across the
//! results on the page, and only a key that types text reaches the search.

use crate::launchpad_pick::{step, typed};
use nonos_app_skeleton::{
    KEY_DOWN, KEY_ENTER, KEY_F1, KEY_LEFT, KEY_RIGHT, KEY_UP, MOD_ALT, MOD_ALTGR, MOD_CTRL,
    MOD_META, MOD_SHIFT,
};

#[test]
fn arrows_walk_the_grid() {
    // Ten results, four to a row: rows 0..4, 4..8 and a short 8..10.
    let go = |sel, code| step(sel, 10, 4, code).unwrap();
    assert_eq!(go(0, KEY_RIGHT), 1);
    assert_eq!(go(0, KEY_LEFT), 0, "the first stays");
    assert_eq!(go(9, KEY_RIGHT), 9, "the last stays");
    assert_eq!(go(3, KEY_RIGHT), 4, "Right wraps to the next row in reading order");
    assert_eq!(go(1, KEY_DOWN), 5);
    assert_eq!(go(5, KEY_UP), 1);
    assert_eq!(go(2, KEY_UP), 2, "the top row stays");
    assert_eq!(go(7, KEY_DOWN), 9, "Down onto the short row lands on its last");
    assert_eq!(go(8, KEY_DOWN), 8, "the bottom row stays");
    assert_eq!(go(42, KEY_LEFT), 8, "a stale selection is clamped first");
}

#[test]
fn steps_hold_on_any_page_shape() {
    for count in 0..20 {
        for cols in 0..9 {
            for sel in 0..count.max(1) {
                for code in [KEY_LEFT, KEY_RIGHT, KEY_UP, KEY_DOWN] {
                    let next = step(sel, count, cols, code).unwrap();
                    assert!(next < count.max(1), "{sel} of {count} by {cols}: {next}");
                }
            }
        }
    }
    assert_eq!(step(0, 10, 4, KEY_ENTER), None);
    assert_eq!(step(0, 10, 4, 'a' as u32), None);
}

#[test]
fn only_text_reaches_the_search() {
    assert_eq!(typed(0, 'a' as u32), Some('a'));
    assert_eq!(typed(MOD_SHIFT, 'A' as u32), Some('A'));
    assert_eq!(typed(MOD_ALTGR, '@' as u32), Some('@'));
    assert_eq!(typed(0, 0xE9), Some('\u{e9}'));
    for code in [KEY_UP, KEY_DOWN, KEY_LEFT, KEY_RIGHT, KEY_F1, 0x1B, 0x7F] {
        assert_eq!(typed(0, code), None, "{code:#x} is a key, not text");
    }
    for flags in [MOD_CTRL, MOD_ALT, MOD_META, MOD_CTRL | MOD_ALT] {
        assert_eq!(typed(flags, 'x' as u32), None, "{flags:#x}+x is a chord");
    }
}
