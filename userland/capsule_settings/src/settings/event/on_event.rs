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

use super::next_section::prev_section;
use super::on_event_browsing::on_event_browsing;
use super::on_event_editing::on_event_editing;
use super::on_hover::{on_hover, rehover};
use super::on_pointer::on_pointer;
use super::on_search_key::on_search_key;
use super::on_section_key::on_section_key;
use super::paste::on_paste;
use super::sign_in_key::sign_in_key;
use super::wheel::wheel;
use crate::settings::state::State;
use nonos_app_skeleton::input::text::is_paste;
use nonos_app_skeleton::{
    EventOutcome, InputEvent, InputKind, KEY_TAB, MOD_ALT, MOD_CTRL, MOD_META, MOD_SHIFT,
};

pub fn on_event(state: &mut State, event: InputEvent) -> EventOutcome {
    if let Some(out) = on_hover(state, &event) {
        return out;
    }
    if event.kind == InputKind::ButtonDown {
        // The sign-in page closes on any press, as it does on Escape.
        if state.wifi_diag.sign_in_open {
            state.wifi_diag.sign_in_open = false;
            return EventOutcome::Repaint;
        }
        return press(state, event.x, event.y);
    }
    if event.kind == InputKind::Wheel && !state.editing {
        let out = wheel(state, event.delta_y);
        rehover(state);
        return out;
    }
    if !event.is_key_down() {
        return EventOutcome::Idle;
    }
    // Ctrl+V or Shift+Insert into whichever field has the keyboard.
    if is_paste(&event) {
        if let Some(out) = on_paste(state) {
            return out;
        }
    }
    if state.search.focused {
        return on_search_key(state, &event);
    }
    if state.editing {
        // A chord is a command, and the editor's only one is paste: Ctrl with
        // a letter typed the letter into the value.
        if event.flags & (MOD_CTRL | MOD_ALT | MOD_META) != 0 {
            return EventOutcome::Idle;
        }
        return on_event_editing(state, event.code);
    }
    if let Some(out) = sign_in_key(state, event.code) {
        return out;
    }
    if let Some(out) = keyboard_only(state, &event) {
        return out;
    }
    if let Some(out) = on_section_key(state, event.code) {
        return out;
    }
    on_event_browsing(state, event.code)
}

/// A press clicks at once, as it always has; the pointer is told first, so
/// the repaint the click asks for already draws the press.
fn press(state: &mut State, x: i32, y: i32) -> EventOutcome {
    state.pointer.pressed(x, y);
    let out = on_pointer(state, x, y);
    if rehover(state) == EventOutcome::Repaint && out == EventOutcome::Idle {
        return EventOutcome::Repaint;
    }
    out
}

/* The two ways round the window that need a modifier, ahead of every page's
 * own keys: Shift+Tab goes back a section as Tab goes on (the Wi-Fi and
 * Bluetooth pages included), and Ctrl+F or / puts the keyboard in the
 * search field, which only a press could focus. */
fn keyboard_only(state: &mut State, event: &InputEvent) -> Option<EventOutcome> {
    let mods = event.flags & (MOD_CTRL | MOD_ALT | MOD_META | MOD_SHIFT);
    let (code, f) = (event.code, |c: u32| c == b'f' as u32 || c == b'F' as u32);
    if code == KEY_TAB && mods == MOD_SHIFT {
        prev_section(state);
        return Some(EventOutcome::Repaint);
    }
    if (mods == MOD_CTRL && f(code)) || (mods & !MOD_SHIFT == 0 && code == b'/' as u32) {
        state.search.focused = true;
        return Some(EventOutcome::Repaint);
    }
    None
}
