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

//! The key chords no window may take. Ctrl+Alt+Esc: However a window
//! behaves (a full screen game, a hung app that never draws again, one that
//! swallows every key), the chord goes to the desktop shell, which brings
//! Process Manager forward to end it. It is held before focus is asked for,
//! so a window that has focus never sees it.
//!
//! Ctrl+Alt+Delete is the secure attention chord: it goes to the shell alone,
//! ahead of any grab or hold, so whatever is on screen a user can bring up
//! the lock screen or the real owner of a prompt knowing no window answered it.
//!
//! Ctrl+Alt+T opens the Terminal or brings it forward. The focused window
//! never sees it, but it is not reserved: under a grab or a hold it goes where
//! every key goes, and the shell never answers it over a prompt.
//!
//! Alt+Tab moves focus to the next window (Shift+Alt+Tab, the one before),
//! the switcher the shell draws. Like Ctrl+Alt+T it goes over focus only.
//! So do Super+L, which locks the screen, and Super+Space, which opens the
//! Launchpad or puts it away, and Super with an arrow, which puts the focused
//! window on the left or right half of the screen, full screen, or back.

/// nonos_libc INPUT_KIND_KEY_DOWN.
const KEY_DOWN: u16 = 0;
/// The code of the escape key.
const KEY_ESC: u32 = 0x1B;
/// The code of the delete key (capsule_driver_ps2_input keymap/set1/keycodes.rs
/// KEYCODE_DEL; app_skeleton input/keys.rs KEY_DELETE).
pub const KEY_DELETE: u32 = 0x120A;
/// The modifier bits a key event carries in its flags (app_skeleton
/// input/modifiers.rs MOD_CTRL and MOD_ALT).
const MOD_CTRL: u16 = 1 << 1;
const MOD_ALT: u16 = 1 << 2;

/// Whether a key event is the press of the reserved chord. Shift or any other
/// modifier held with it does not stop it being the chord.
pub fn is_reserved_chord(kind: u16, code: u32, flags: u16) -> bool {
    kind == KEY_DOWN && code == KEY_ESC && flags & MOD_CTRL != 0 && flags & MOD_ALT != 0
}

/// Whether a key event is the press of the secure attention chord.
pub fn is_secure_attention(kind: u16, code: u32, flags: u16) -> bool {
    kind == KEY_DOWN && code == KEY_DELETE && flags & MOD_CTRL != 0 && flags & MOD_ALT != 0
}

/// The letter T, as the keymaps deliver it with Ctrl and Alt held.
const KEY_T: u32 = b't' as u32;
const KEY_T_UP: u32 = b'T' as u32;

/// Whether a key event is the press of the Terminal chord.
pub fn is_terminal_chord(kind: u16, code: u32, flags: u16) -> bool {
    let t = code == KEY_T || code == KEY_T_UP;
    kind == KEY_DOWN && t && flags & MOD_CTRL != 0 && flags & MOD_ALT != 0
}

/// The code of the tab key (app_skeleton input/keys.rs KEY_TAB).
const MOD_SHIFT: u16 = 1 << 0;
const KEY_F: u32 = b'f' as u32;
const KEY_F_UP: u32 = b'F' as u32;

/// Ctrl+Alt+Shift+F: the shell turns the frame trace of the compositor on or off.
pub fn is_trace_chord(kind: u16, code: u32, flags: u16) -> bool {
    let f = code == KEY_F || code == KEY_F_UP;
    let held = MOD_CTRL | MOD_ALT | MOD_SHIFT;
    kind == KEY_DOWN && f && flags & held == held
}

const MOD_META: u16 = 1 << 3;
const KEY_L: u32 = b'l' as u32;
const KEY_L_UP: u32 = b'L' as u32;

/// Super+L: lock the screen. Super alone of the modifiers, so Ctrl+Super+L
/// and the like stay those of the focused window.
pub fn is_lock_chord(kind: u16, code: u32, flags: u16) -> bool {
    let l = code == KEY_L || code == KEY_L_UP;
    let others = MOD_CTRL | MOD_ALT | MOD_SHIFT;
    kind == KEY_DOWN && l && flags & MOD_META != 0 && flags & others == 0
}

const KEY_SPACE: u32 = 0x20;

/// Super+Space: open the Launchpad, or put it away. Super alone of the
/// modifiers, as for Super+L.
pub fn is_launchpad_chord(kind: u16, code: u32, flags: u16) -> bool {
    let others = MOD_CTRL | MOD_ALT | MOD_SHIFT;
    kind == KEY_DOWN && code == KEY_SPACE && flags & MOD_META != 0 && flags & others == 0
}

const KEY_TAB: u32 = 0x09;

/// Whether a key event is the press of the chord of the window switcher: Tab with
/// Alt and without Ctrl, so Ctrl+Tab and Ctrl+Alt+Tab stay those of the window.
pub fn is_switch_chord(kind: u16, code: u32, flags: u16) -> bool {
    kind == KEY_DOWN && code == KEY_TAB && flags & MOD_ALT != 0 && flags & MOD_CTRL == 0
}

/// The arrow keys (app_skeleton input/keys.rs KEY_UP to KEY_RIGHT).
const ARROW_UP: u32 = 0x1201;
const ARROW_DOWN: u32 = 0x1202;
const ARROW_LEFT: u32 = 0x1203;
const ARROW_RIGHT: u32 = 0x1204;

/// Super and an arrow, Super alone of the modifiers as for Super+L: the side
/// word the shell passes on to the focused window (app_skeleton runner
/// snap_rule.rs), 1 left, 2 right, 3 up (full screen), 4 down (back).
pub fn snap_side(kind: u16, code: u32, flags: u16) -> Option<u32> {
    let others = MOD_CTRL | MOD_ALT | MOD_SHIFT;
    if kind != KEY_DOWN || flags & MOD_META == 0 || flags & others != 0 {
        return None;
    }
    match code {
        ARROW_LEFT => Some(1),
        ARROW_RIGHT => Some(2),
        ARROW_UP => Some(3),
        ARROW_DOWN => Some(4),
        _ => None,
    }
}
