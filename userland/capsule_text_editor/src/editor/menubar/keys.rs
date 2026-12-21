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
//! The ink of the duration beside a command block.
//! The menu bar from the keyboard. F10 opens it on its first title, Left and
//! Right step between titles, Up and Down move the held row, Enter runs it,
//! and any other key closes the menu without reaching the document. So every
//! row, the ones with no shortcut of their own included, runs without a
//! pointer.

use nonos_app_skeleton::{KEY_DOWN, KEY_ENTER, KEY_F1, KEY_LEFT, KEY_RIGHT, KEY_UP};
use nonos_toolkit::widgets::Menu;

use super::items::{items, TITLES};

/// F10, the key that opens a menu bar by custom.
pub(in crate::editor) const KEY_F10: u32 = KEY_F1 + 9;

/// What a key does to the menu bar.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(in crate::editor) enum Keyed {
    /// Not a menu key: the document has it.
    Pass,
    /// The menu is open on this title with this row held.
    Open(usize, Option<usize>),
    /// The menu closes.
    Closed,
    /// The menu closes and runs this title's row.
    Run(usize, usize),
}

/// What `code` does to the menu bar open on `open` with `row` held.
pub(in crate::editor) fn menu_key(open: Option<usize>, row: Option<usize>, code: u32) -> Keyed {
    let n = TITLES.len();
    let Some(t) = open else {
        return if code == KEY_F10 { Keyed::Open(0, first(0)) } else { Keyed::Pass };
    };
    let title = |t: usize| Keyed::Open(t, first(t));
    match code {
        KEY_LEFT => title((t + n - 1) % n),
        KEY_RIGHT => title((t + 1) % n),
        KEY_UP => Keyed::Open(t, Menu::next(&items(t), row, -1)),
        KEY_DOWN => Keyed::Open(t, Menu::next(&items(t), row, 1)),
        KEY_ENTER => row.map_or(Keyed::Open(t, row), |r| Keyed::Run(t, r)),
        _ => Keyed::Closed,
    }
}

fn first(t: usize) -> Option<usize> {
    Menu::next(&items(t), None, 1)
}
