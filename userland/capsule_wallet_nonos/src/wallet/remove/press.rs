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

//! The presses and keys of the screen that removes the wallet.

use nonos_app_skeleton::{EventOutcome, KEY_BACKSPACE, KEY_ENTER, KEY_ESC};
use zeroize::Zeroize;

use super::unsettled::standing;
use super::{act, prove};
use crate::wallet::backup::Step;
use crate::wallet::clock::now_s;
use crate::wallet::screen::hits::Press;
use crate::wallet::state::{State, VIEW_BACKUP, VIEW_REMOVE, VIEW_SETTINGS, WORDS_NONE};

/// Room for 24 words of eight letters and the spaces between them.
const MOST: usize = 24 * 9;

/// From Settings: the meter is asked, so what is said of it is of now.
pub fn open(state: &mut State) -> EventOutcome {
    state.remove.wipe();
    /* The Private side's own account goes with the words it comes from. */
    if state.acct.words != WORDS_NONE {
        let _ = crate::wallet::accounts::ensure_settle(state);
    }
    state.meter.account = crate::wallet::meter::call::account(0);
    state.view = VIEW_REMOVE;
    state.scroll = 0;
    state.failure = None;
    EventOutcome::Repaint
}

fn leave(state: &mut State) -> EventOutcome {
    state.remove.wipe();
    state.view = VIEW_SETTINGS;
    state.scroll = 0;
    EventOutcome::Repaint
}

/// Whether the words, the key or the password may be asked for now.
pub fn asks(state: &State) -> bool {
    !state.remove.proved && standing(state, now_s()).open.is_empty()
}

pub fn click(state: &mut State, press: Press) -> EventOutcome {
    match press {
        Press::Dismiss => state.remove.said = None,
        /* Only a hold comes here (event/hold_sign.rs). */
        Press::Footer(0) if state.remove.proved => act::act(state),
        Press::Footer(0) if asks(state) => prove::check(state),
        Press::Footer(2) if asks(state) && state.acct.words != WORDS_NONE => {
            state.remove.typed.zeroize();
            (state.remove.checking, state.remove.said) = (true, None);
            state.backup.wipe();
            state.backup.step = Step::Retype;
            state.view = VIEW_BACKUP;
        }
        Press::Footer(1) | Press::Back => return leave(state),
        _ => return EventOutcome::Idle,
    }
    state.scroll = 0;
    EventOutcome::Repaint
}

pub fn key(state: &mut State, code: u32) -> Option<EventOutcome> {
    if state.view != VIEW_REMOVE {
        return None;
    }
    if code == KEY_ESC {
        return Some(leave(state));
    }
    if !asks(state) {
        return None;
    }
    if code == KEY_ENTER && state.focus.selected.is_none() {
        prove::check(state);
        return Some(EventOutcome::Repaint);
    }
    let r = &mut state.remove;
    if code == KEY_BACKSPACE {
        crate::wallet::backup::flow::untype(&mut r.typed);
    } else {
        let ch = u8::try_from(code).ok().filter(|c| c.is_ascii_alphanumeric() || *c == b' ')?;
        if r.typed.capacity() < MOST {
            r.typed.zeroize();
            r.typed.reserve_exact(MOST);
        }
        if r.typed.len() < MOST {
            r.typed.push(char::from(ch.to_ascii_lowercase()));
        }
    }
    r.said = None;
    Some(EventOutcome::Repaint)
}

/// On the tick: the backup opened under its password is as good as the
/// words, and a screen left in any way keeps nothing. True when it changed.
pub fn tick(state: &mut State) -> bool {
    if state.remove.checking && state.view == VIEW_BACKUP {
        if state.backup.step != Step::Opens {
            return false;
        }
        state.backup.wipe();
        state.backup.step = Step::Form;
        (state.remove.checking, state.remove.proved) = (false, true);
        state.view = VIEW_REMOVE;
        return true;
    }
    let r = &state.remove;
    if state.view != VIEW_REMOVE && (r.proved || r.checking || !r.typed.is_empty()) {
        state.remove.wipe();
    }
    false
}
