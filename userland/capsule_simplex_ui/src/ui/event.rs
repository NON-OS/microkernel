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

//! Keys and presses to the model. Up and Down move through the chats, Tab
//! moves between the list and the compose line, Ctrl+K searches, Enter
//! sends, Ctrl+V pastes and Ctrl+C copies. A press opens the chat under it,
//! gives the compose line the keys, or does what the key it is on does.

use nonos_app_skeleton::input::text::{is_paste, typed_char};
use nonos_app_skeleton::scroll::{MAX_NOTCHES, WHEEL_LINES};
use nonos_app_skeleton::{
    clipboard_copy, clipboard_paste, clipboard_paste_line, EventOutcome, InputEvent, InputKind,
    KEY_BACKSPACE, KEY_DELETE, KEY_DOWN, KEY_ENTER, KEY_ESC, KEY_PAGE_DOWN, KEY_PAGE_UP, KEY_TAB,
    KEY_UP, MOD_CTRL,
};

use super::app::SimplexUi;
use super::hit::{self, Press};
use super::metrics::Metrics;
use crate::model::history::PAGE_STEP;
use crate::model::screen::screen;
use crate::model::Key;

/// The paste buffer: a compose line's worth.
const PASTE_MAX: usize = crate::model::compose::MAX_COMPOSE;

fn key_of(event: &InputEvent) -> Option<Key> {
    let ctrl = event.flags & MOD_CTRL != 0;
    Some(match event.code {
        0x6B | 0x4B if ctrl => Key::Search,
        0x6E | 0x4E if ctrl => Key::Invite,
        0x64 | 0x44 if ctrl => Key::Address,
        0x6C | 0x4C if ctrl => Key::Connect,
        0x61 | 0x41 if ctrl => Key::Accept,
        0x74 | 0x54 if ctrl => Key::Timer,
        KEY_DELETE => Key::Delete,
        KEY_PAGE_UP => Key::Scroll(PAGE_STEP as i32),
        KEY_PAGE_DOWN => Key::Scroll(-(PAGE_STEP as i32)),
        KEY_UP => Key::Up,
        KEY_DOWN => Key::Down,
        KEY_TAB => Key::Tab,
        KEY_ENTER => Key::Enter,
        KEY_ESC => Key::Esc,
        KEY_BACKSPACE => Key::Backspace,
        _ => Key::Char(typed_char(event)?),
    })
}

fn paste(app: &mut SimplexUi) -> bool {
    let mut buf = [0u8; PASTE_MAX];
    if app.model.takes_lines() {
        let Ok(n) = clipboard_paste(&mut buf) else { return false };
        let text = match core::str::from_utf8(&buf[..n]) {
            Ok(text) => text,
            Err(e) => core::str::from_utf8(&buf[..e.valid_up_to()]).unwrap_or_default(),
        };
        app.model.insert(&crate::model::connect::joined(text));
        return true;
    }
    let Ok(Some(line)) = clipboard_paste_line(&mut buf) else { return false };
    app.model.insert(line.text);
    true
}

/// A wheel notch away from the person moves the view toward older items,
/// as the skeleton's wheel rule has every view move (scroll.rs).
fn wheel(event: &InputEvent) -> Key {
    let notches = event.delta_y.clamp(-(MAX_NOTCHES as i32), MAX_NOTCHES as i32);
    Key::Scroll(notches * WHEEL_LINES as i32)
}

/// A press at `x`, `y`: true when it changed what is shown.
fn press(app: &mut SimplexUi, x: i32, y: i32) -> bool {
    let screen = screen(app.link.start().map(|s| &*s));
    match hit::press(&app.model, screen, Metrics::now(), app.size, x, y) {
        Some(Press::Chat(at)) => app.model.open_at(at),
        Some(Press::Compose) => app.model.press_compose(),
        Some(Press::Key(key)) => app.model.on_key(key),
        None => false,
    }
}

pub fn on_event(app: &mut SimplexUi, event: InputEvent) -> EventOutcome {
    if event.kind == InputKind::ButtonDown && app.link.start().is_some_and(|s| s.restart()) {
        return EventOutcome::Repaint;
    }
    if event.kind == InputKind::ButtonDown {
        let changed = press(app, event.x, event.y);
        return if app.pump() || changed { EventOutcome::Repaint } else { EventOutcome::Idle };
    }
    if event.kind == InputKind::Wheel {
        let moved = app.model.on_key(wheel(&event));
        return if app.pump() || moved { EventOutcome::Repaint } else { EventOutcome::Idle };
    }
    if !event.is_key_down() {
        return EventOutcome::Idle;
    }
    let ctrl = event.flags & MOD_CTRL != 0;
    let changed = if is_paste(&event) {
        paste(app)
    } else if ctrl && matches!(event.code, 0x72 | 0x52) {
        app.link.start().is_some_and(|s| s.restart())
    } else if ctrl && matches!(event.code, 0x63 | 0x43) {
        if let Some(text) = app.model.copy_text() {
            let _ = clipboard_copy(text.as_bytes());
        }
        false
    } else {
        key_of(&event).is_some_and(|key| app.model.on_key(key))
    };
    if app.pump() || changed {
        EventOutcome::Repaint
    } else {
        EventOutcome::Idle
    }
}
