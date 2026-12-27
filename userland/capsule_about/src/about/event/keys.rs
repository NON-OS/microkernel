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

use nonos_app_skeleton::{
    EventOutcome, KEY_DOWN, KEY_END, KEY_ENTER, KEY_ESC, KEY_HOME, KEY_PAGE_DOWN, KEY_PAGE_UP,
    KEY_TAB, KEY_UP, MOD_SHIFT,
};

use super::proofs::act;
use super::scroll::{jump, line, page};
use crate::about::section::Section;
use crate::about::state::State;
use crate::about::ui::status_bar::Key;

pub fn on_key(state: &mut State, code: u32, flags: u16) -> EventOutcome {
    match code {
        KEY_ESC => return act(state, Key::Back),
        KEY_TAB if flags & MOD_SHIFT != 0 => state.select_prev_section(),
        KEY_TAB => state.select_next_section(),
        KEY_UP => return line(state, -1),
        KEY_DOWN => return line(state, 1),
        KEY_PAGE_UP => return page(state, -1),
        KEY_PAGE_DOWN => return page(state, 1),
        KEY_HOME => return jump(state, false),
        KEY_END => return jump(state, true),
        _ if state.section == Section::Proofs => return letter(state, code),
        _ => return EventOutcome::Idle,
    }
    EventOutcome::Repaint
}

fn letter(state: &mut State, code: u32) -> EventOutcome {
    let key = match u8::try_from(code).map(|b| b.to_ascii_lowercase()) {
        _ if code == KEY_ENTER => Key::Open,
        Ok(b'r') => Key::Again,
        Ok(b'c') => Key::Copy,
        Ok(b'q') => Key::Code,
        Ok(b'v') => Key::Verify,
        Ok(b'x') => Key::Change,
        _ => return EventOutcome::Idle,
    };
    act(state, key)
}
