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

//! What one key-down does to the command palette. The decision is apart
//! from the Terminal so a host proof can drive it key by key.

use nonos_app_skeleton::input::text::typed_char;
use nonos_app_skeleton::{
    InputEvent, KEY_BACKSPACE, KEY_DOWN, KEY_ENTER, KEY_ESC, KEY_UP, MOD_CTRL, MOD_META, MOD_SHIFT,
};

const KEY_K: u32 = 0x4B;
const KEY_K_LO: u32 = 0x6B;

/// The answer of the palette to a key-down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Not for the palette: the event goes on to the rest of the window.
    Pass,
    Open,
    Close,
    Pick,
    Up,
    Down,
    Erase,
    /// A printable ASCII byte for the query.
    Type(u8),
    /// Held by the open palette and dropped: a chord or a key it has no use for.
    Swallow,
}

/// Decide what `event` does to a palette that is `open` or closed. Only a
/// key-down counts. Closed, only the opener is taken. Open, every key-down
/// is taken, so nothing reaches the shell line behind it, and only a key
/// that types text (no Ctrl, Alt or Meta) reaches the query.
pub fn decide(open: bool, event: &InputEvent) -> Key {
    if !event.is_key_down() {
        return Key::Pass;
    }
    let opener = opens(event.flags, event.code);
    if !open {
        return if opener { Key::Open } else { Key::Pass };
    }
    match event.code {
        _ if opener => Key::Close,
        KEY_ESC => Key::Close,
        KEY_ENTER => Key::Pick,
        KEY_UP => Key::Up,
        KEY_DOWN => Key::Down,
        KEY_BACKSPACE => Key::Erase,
        _ => match typed_char(event) {
            Some(ch) if ch.is_ascii() && !ch.is_ascii_control() => Key::Type(ch as u8),
            _ => Key::Swallow,
        },
    }
}

/// Ctrl+K, or the command key on a host that lets one through. Shift is
/// excluded so Ctrl+Shift+K still reaches the kill-to-end of the line editor.
fn opens(flags: u16, code: u32) -> bool {
    flags & (MOD_CTRL | MOD_META) != 0 && flags & MOD_SHIFT == 0 && matches!(code, KEY_K | KEY_K_LO)
}
