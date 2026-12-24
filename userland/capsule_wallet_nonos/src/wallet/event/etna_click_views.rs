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

//! The first screen and the home screen, as presses.

use nonos_app_skeleton::EventOutcome;

use super::etna_click::go;
use crate::wallet::screen;
use crate::wallet::screen::hits::Press;
use crate::wallet::state::{
    State, VIEW_ACCOUNTS, VIEW_IMPORT, VIEW_NOX, VIEW_RECEIVE, VIEW_RECOVER,
};

/// A wallet whose words nobody confirmed: finish it or remove it.
pub(super) fn unfinished(state: &mut State, press: Press) -> EventOutcome {
    use super::custody::unfinished::{finish, remove};
    match press {
        Press::Footer(0) if !state.keys.armed => finish(state),
        Press::Footer(1) => remove(state),
        /* Keep it, once Remove it was pressed. */
        Press::Footer(0) | Press::Dismiss => {
            state.failure = None;
            state.keys.armed = false;
            EventOutcome::Repaint
        }
        _ => EventOutcome::Idle,
    }
}

/// The first screen: make a wallet, import a key, or restore from words
/// or from a backup file.
pub(super) fn welcome(state: &mut State, press: Press) -> EventOutcome {
    use super::custody::generate::{generate, stop};
    match state.vault.making {
        Some(m) if m.running => {
            return if press == Press::Footer(0) { stop(state) } else { EventOutcome::Idle };
        }
        Some(_) if press == Press::Footer(0) => return generate(state),
        _ => {}
    }
    match press {
        Press::Footer(0) => match super::may_replace(state) {
            Ok(()) => generate(state),
            Err(why) => {
                state.failure = Some(why);
                EventOutcome::Repaint
            }
        },
        Press::Dismiss => {
            state.failure = None;
            state.keys.armed = false;
            EventOutcome::Repaint
        }
        Press::Footer(1) => screen::custody::click::open(state, VIEW_IMPORT),
        Press::Footer(3) => crate::wallet::backup::restore_calls::open(state),
        Press::Footer(2) => screen::custody::click::open(state, VIEW_RECOVER),
        _ => EventOutcome::Idle,
    }
}

pub(super) fn home(state: &mut State, press: Press) -> EventOutcome {
    match press {
        Press::Send => screen::pay::click::open(state),
        Press::Receive => {
            crate::wallet::shield::open::ensure(state);
            if state.side == crate::wallet::state::side::Side::Private {
                crate::wallet::shield::pool_address::fetch(state);
            }
            go(state, VIEW_RECEIVE)
        }
        Press::Shield => screen::shield::click::open(state),
        Press::Row(0) => go(state, VIEW_NOX),
        Press::Accounts => {
            crate::wallet::accounts::ensure_root(state);
            go(state, VIEW_ACCOUNTS)
        }
        _ => EventOutcome::Idle,
    }
}
