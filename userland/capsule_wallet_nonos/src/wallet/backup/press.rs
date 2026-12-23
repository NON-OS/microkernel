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

//! The backup screen's presses and keys. Leaving it, in any way, wipes the
//! passwords; nothing is typed while the keyring works.

use nonos_app_skeleton::{EventOutcome, KEY_BACKSPACE, KEY_ENTER, KEY_ESC};
use zeroize::Zeroize;

use super::flow::Step;
use crate::wallet::screen::hits::Press;
use crate::wallet::state::{State, VIEW_SETTINGS};

/// Leave for Settings, the passwords wiped; a file being made is let finish.
pub fn leave(state: &mut State) -> EventOutcome {
    state.backup.wipe();
    if !state.backup.busy() {
        state.backup.step = Step::Form;
    }
    state.view = VIEW_SETTINGS;
    EventOutcome::Repaint
}

pub fn click(state: &mut State, press: Press) -> EventOutcome {
    let f = &mut state.backup;
    match press {
        Press::Field(i) if f.step == Step::Form => f.focus = i.min(1),
        Press::Dismiss => f.said = None,
        Press::Footer(0) => super::save(state),
        Press::Footer(1) | Press::Back => return leave(state),
        Press::Footer(2) => {
            f.wipe();
            f.step = Step::Form;
        }
        _ => return EventOutcome::Idle,
    }
    EventOutcome::Repaint
}

/// A key on the form; None for the keys every screen shares (Tab, F6).
pub fn key(state: &mut State, code: u32) -> Option<EventOutcome> {
    if code == KEY_ESC {
        return Some(leave(state));
    }
    if code == KEY_ENTER && state.focus.selected.is_none() {
        super::save(state);
        return Some(EventOutcome::Repaint);
    }
    let f = &mut state.backup;
    if f.step != Step::Form {
        return None;
    }
    let field = if f.focus == 0 { &mut f.password } else { &mut f.again };
    if code == KEY_BACKSPACE {
        if let Some(ch) = field.pop() {
            let mut gone = [0u8; 4];
            let _ = ch.encode_utf8(&mut gone);
            gone.zeroize();
        }
        f.said = None;
        return Some(EventOutcome::Repaint);
    }
    let ch = char::from_u32(code).filter(|c| (' '..='~').contains(c))?;
    if field.len() < nonos_backup::wire::MAX_PASSWORD {
        field.push(ch);
    }
    f.said = None;
    Some(EventOutcome::Repaint)
}
