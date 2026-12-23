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
//! The restore screen's presses and keys.

use nonos_app_skeleton::{EventOutcome, KEY_BACKSPACE, KEY_ENTER, KEY_ESC};

use super::flow::{takes, untype};
use super::restore::At;
use super::restore_calls::{ask, close, list, pick, take};
use crate::wallet::screen::hits::Press;
use crate::wallet::state::{State, VIEW_HOME, VIEW_SETTINGS};

/// Back one step: from the password or the wallet shown to the files, and
/// from the files to where the screen was opened from.
fn back(state: &mut State) -> EventOutcome {
    let from = state.restore.at;
    close(state);
    if matches!(from, At::Pick | At::Opening | At::Dropped) {
        state.view = if state.acct.address_ready { VIEW_SETTINGS } else { VIEW_HOME };
    }
    state.scroll = 0;
    EventOutcome::Repaint
}

pub fn click(state: &mut State, press: Press) -> EventOutcome {
    match (state.restore.at, press) {
        (At::Pick, Press::Row(i)) => pick(state, usize::from(i)),
        (At::Pick, Press::Footer(2)) => {
            state.restore.said = None;
            list(state);
        }
        (At::Password, Press::Footer(0)) => ask(state),
        (At::Confirm(_), Press::Footer(0)) => take(state),
        (_, Press::Footer(1) | Press::Back) => return back(state),
        (_, Press::Dismiss) => state.restore.said = None,
        (At::Password, Press::Field(_)) => {}
        _ => return EventOutcome::Idle,
    }
    EventOutcome::Repaint
}

/// A key on it; None for the keys every screen shares.
pub fn key(state: &mut State, code: u32) -> Option<EventOutcome> {
    if code == KEY_ESC {
        return Some(back(state));
    }
    if state.restore.at != At::Password {
        return None;
    }
    if code == KEY_ENTER && state.focus.selected.is_none() {
        ask(state);
    } else if code == KEY_BACKSPACE {
        untype(&mut state.restore.password);
        state.restore.said = None;
    } else {
        state.restore.typed(char::from_u32(code).filter(|c| takes(*c))?);
    }
    Some(EventOutcome::Repaint)
}
