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

use super::flow::{takes, untype, Step};
use super::retype;
use crate::wallet::screen::hits::Press;
use crate::wallet::state::{State, VIEW_REMOVE, VIEW_SETTINGS};

/// Leave for Settings, the passwords wiped; a file being made is let finish.
pub fn leave(state: &mut State) -> EventOutcome {
    state.backup.wipe();
    if !state.backup.busy() {
        state.backup.step = Step::Form;
    }
    /* Asked for by the removal, it goes back there. */
    state.view = if state.remove.checking { VIEW_REMOVE } else { VIEW_SETTINGS };
    state.remove.checking = false;
    EventOutcome::Repaint
}

pub fn click(state: &mut State, press: Press) -> EventOutcome {
    let f = &mut state.backup;
    match press {
        Press::Field(i) if f.step == Step::Form => f.focus = i.min(1),
        Press::Dismiss => f.said = None,
        Press::Footer(0) if f.step == Step::Retype => retype::ask(state),
        Press::Footer(0) => super::save(state),
        Press::Footer(3) if f.step == Step::Saved => retype::begin(f),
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
        match state.backup.step {
            Step::Retype => retype::ask(state),
            Step::Saved => retype::begin(&mut state.backup),
            Step::Opens => return Some(leave(state)),
            _ => super::save(state),
        }
        return Some(EventOutcome::Repaint);
    }
    let f = &mut state.backup;
    if !matches!(f.step, Step::Form | Step::Retype) {
        return None;
    }
    if code == KEY_BACKSPACE {
        untype(if f.focus == 0 { &mut f.password } else { &mut f.again });
        f.said = None;
        return Some(EventOutcome::Repaint);
    }
    let ch = char::from_u32(code).filter(|c| takes(*c))?;
    f.typed(ch);
    f.said = None;
    Some(EventOutcome::Repaint)
}
