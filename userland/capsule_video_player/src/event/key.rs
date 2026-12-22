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

use super::action::Action;
use crate::catalog::folders::ROOTS;
use crate::ui::screen::{Route, NAV};

pub const KEY_BACKSPACE: u32 = 0x08;
pub const KEY_ENTER: u32 = 0x0D;
pub const KEY_ESC: u32 = 0x1B;
pub const KEY_UP: u32 = 0x1201;
pub const KEY_DOWN: u32 = 0x1202;
pub const KEY_LEFT: u32 = 0x1203;
pub const KEY_RIGHT: u32 = 0x1204;

const SKIP_SECS: i32 = 10;

/// Keys on the library pages. Printable keys type into the search field,
/// which filters the list as it changes.
pub fn from_library_key(code: u32) -> Action {
    match code {
        KEY_ESC => Action::Close,
        KEY_ENTER => Action::OpenSelected,
        KEY_UP => Action::MoveSel(-1),
        KEY_DOWN => Action::MoveSel(1),
        KEY_BACKSPACE => Action::Erase,
        0x20..=0x7E => Action::Type(code as u8),
        _ => Action::None,
    }
}

/// Keys with Ctrl or Alt on the library pages, for what only a click did:
/// Ctrl+1 and Ctrl+2 the two pages, Ctrl+G the grid or the list, Alt+0
/// every folder and Alt+1 on each folder in turn. Letters alone type into
/// the search, so these keep off them.
pub fn from_library_chord(code: u32, ctrl: bool, alt: bool) -> Action {
    let digit = code.checked_sub(0x30).filter(|&d| d <= 9).map(|d| d as usize);
    match (ctrl, alt, digit) {
        (true, false, Some(d)) if (1..=NAV.len()).contains(&d) => Action::Goto(NAV[d - 1]),
        (false, true, Some(0)) => Action::Folder(None),
        (false, true, Some(d)) if d <= ROOTS.len() => Action::Folder(Some(d - 1)),
        (true, false, None) if matches!(code, 0x47 | 0x67) => Action::ToggleGrid,
        _ => Action::None,
    }
}

pub fn from_key(code: u32) -> Action {
    match code {
        KEY_ESC => return Action::Close,
        KEY_LEFT => return Action::SeekBy(-SKIP_SECS),
        KEY_RIGHT => return Action::SeekBy(SKIP_SECS),
        _ => {}
    }
    if code > 0x7F {
        return Action::None;
    }
    match code as u8 {
        b' ' => Action::TogglePlay,
        b'l' | b'L' => Action::ShowLibrary,
        b'0' => Action::Restart,
        b'i' | b'I' => Action::Goto(Route::Details),
        _ => Action::None,
    }
}
