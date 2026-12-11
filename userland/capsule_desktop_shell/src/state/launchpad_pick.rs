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

//! The Launchpad from the keyboard: which key types into its search, and
//! where an arrow moves the selection among the results on the page.

use nonos_app_skeleton::input::text::text_char;
use nonos_app_skeleton::{KEY_DOWN, KEY_LEFT, KEY_RIGHT, KEY_UP, MOD_ALT, MOD_CTRL, MOD_META};

/// The character a key types into the search: none for a chord with Ctrl,
/// Alt or Meta, a control character, or one of the keymap own keys
/// (arrows, function keys), which share numbers with real characters.
pub fn typed(flags: u16, code: u32) -> Option<char> {
    if flags & (MOD_CTRL | MOD_ALT | MOD_META) != 0 {
        return None;
    }
    text_char(code)
}

/// The selection after `code` among `count` results laid out `cols` to a
/// row, from `sel`; None when `code` is not an arrow. Left and Right step
/// along the reading order, Up and Down a row; a step past either end
/// stays, and Down onto a short last row lands on its final result.
pub fn step(sel: usize, count: usize, cols: usize, code: u32) -> Option<usize> {
    let (last, cols) = (count.saturating_sub(1), cols.max(1));
    let sel = sel.min(last);
    Some(match code {
        KEY_LEFT => sel.saturating_sub(1),
        KEY_RIGHT => (sel + 1).min(last),
        KEY_UP => sel.checked_sub(cols).unwrap_or(sel),
        KEY_DOWN if sel / cols < last / cols => (sel + cols).min(last),
        KEY_DOWN => sel,
        _ => return None,
    })
}
