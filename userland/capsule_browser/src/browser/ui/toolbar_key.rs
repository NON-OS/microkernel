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
//! The toolbar's buttons by key, so none of them needs a pointer.

use nonos_app_skeleton::{
    KEY_DELETE, KEY_F1, KEY_HOME, KEY_LEFT, KEY_RIGHT, MOD_ALT, MOD_CTRL, MOD_SHIFT,
};

use super::toolbar_geom::Part;

/// F5 reloads a page by custom, and F9 opens the reader.
const KEY_F5: u32 = KEY_F1 + 4;
const KEY_F9: u32 = KEY_F1 + 8;

/// The toolbar button a key stands for, by the keys other browsers give
/// them: Alt+Left and Alt+Right step back and forward, F5 or Ctrl+R reloads
/// (and stops a page still loading), Alt+Home goes home, Ctrl+D stars the
/// page, F9 reads it, Ctrl+B turns the sidebar, Ctrl+Shift+A shows the
/// tabs and Ctrl+, opens the route settings. Ctrl+L, Alt+D and F6 already
/// reach the address pill. None for any other key.
pub fn toolbar_part(code: u32, flags: u16) -> Option<Part> {
    let (ctrl, alt, shift) = (flags & MOD_CTRL != 0, flags & MOD_ALT != 0, flags & MOD_SHIFT != 0);
    let letter = u8::try_from(code).ok().map(|b| b.to_ascii_lowercase());
    Some(match (code, letter) {
        (KEY_LEFT, _) if alt && !ctrl => Part::Back,
        (KEY_RIGHT, _) if alt && !ctrl => Part::Fwd,
        (KEY_HOME, _) if alt && !ctrl => Part::Home,
        (KEY_F5, _) if !alt => Part::Reload,
        (_, Some(b'r')) if ctrl && !alt && !shift => Part::Reload,
        (_, Some(b'd')) if ctrl && !alt && !shift => Part::Star,
        (KEY_F9, _) if !ctrl && !alt => Part::Reader,
        (_, Some(b'b')) if ctrl && !alt && !shift => Part::Sidebar,
        (_, Some(b'a')) if ctrl && shift && !alt => Part::Tabs,
        (_, Some(b',')) if ctrl && !alt => Part::Route,
        _ => return None,
    })
}

/// Ctrl+Shift+Delete forgets the site of the page in view: its cookies on
/// every network and its kept connections. Taken wherever the keyboard is,
/// as other browsers take it for clearing what was kept.
pub fn forget_key(code: u32, flags: u16) -> bool {
    code == KEY_DELETE && flags & (MOD_CTRL | MOD_SHIFT | MOD_ALT) == MOD_CTRL | MOD_SHIFT
}
