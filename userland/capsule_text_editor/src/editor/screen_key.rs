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

//! The keys that change screen, so Home and Settings are not reached only
//! from the activity bar: Ctrl+1, Ctrl+2 and Ctrl+3 show the bar's rows in
//! its order, and Esc on Home or Settings goes back to the editor.

use nonos_app_skeleton::{KEY_ESC, MOD_ALT, MOD_CTRL, MOD_SHIFT};

use crate::editor::activity_bar::ROWS;
use crate::editor::screen::Screen;

/// The screen the key `code` with `flags` shows from `now`, if it is one.
pub fn screen_key(code: u32, flags: u16, now: Screen) -> Option<Screen> {
    let held = flags & (MOD_CTRL | MOD_SHIFT | MOD_ALT);
    match code {
        0x31..=0x39 if held == MOD_CTRL => ROWS.get((code - 0x31) as usize).map(|&(s, _)| s),
        KEY_ESC if held == 0 && now != Screen::Editor => Some(Screen::Editor),
        _ => None,
    }
}
