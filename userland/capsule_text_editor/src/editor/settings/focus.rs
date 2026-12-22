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

//! The Settings screen from the keyboard. Down and Tab move the focus to the
//! next control, the rail's rows and then the section's, Up and Shift+Tab to
//! the one before, and Enter or Space acts on it as a press does.

use nonos_app_skeleton::{KEY_DOWN, KEY_ENTER, KEY_TAB, KEY_UP, MOD_SHIFT};

use super::geom::NAV_LABELS;
use super::pick::{act, Pick};
use super::sect::section;
use super::state::{focus_at, set_focus_at, state};

/// The control at place `i` of the walk while section `nav` is on show.
fn walk(nav: usize, i: usize) -> Option<Pick> {
    let rows = section(nav).map_or(0, |s| s.rows.len());
    match i.checked_sub(NAV_LABELS.len()) {
        None => Some(Pick::Nav(i)),
        Some(r) if r < rows => Some(Pick::Row(r)),
        Some(_) => None,
    }
}

/// How many controls the walk holds while section `nav` is on show.
fn len(nav: usize) -> usize {
    NAV_LABELS.len() + section(nav).map_or(0, |s| s.rows.len())
}

/// The focused control, when it is on show.
pub(super) fn focused() -> Option<Pick> {
    walk(state().nav, focus_at()?)
}

/// What the key `code` with `flags` did; false when it is not one here.
pub(super) fn focus_key(code: u32, flags: u16) -> bool {
    let (nav, back) = (state().nav, flags & MOD_SHIFT != 0);
    let n = len(nav);
    let at = focus_at().filter(|&i| i < n);
    let next = match code {
        KEY_DOWN | KEY_TAB if !(code == KEY_TAB && back) => at.map_or(0, |i| (i + 1) % n),
        KEY_UP | KEY_TAB => at.map_or(n - 1, |i| (i + n - 1) % n),
        KEY_ENTER | 0x20 => {
            return focused().is_some_and(|p| {
                act(p);
                true
            })
        }
        _ => return false,
    };
    set_focus_at(Some(next));
    true
}
