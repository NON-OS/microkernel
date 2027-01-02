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

//! A press, sent to the screen it was drawn on.

use nonos_app_skeleton::EventOutcome;

use super::etna_click_receive::receive;
use super::etna_click_views::{home, welcome};
use crate::wallet::screen;
use crate::wallet::screen::hits::{at, Press};
use crate::wallet::state::{
    State, VIEW_ACCOUNTS, VIEW_ACTIVITY, VIEW_BACKUP, VIEW_EXPORT, VIEW_IMPORT, VIEW_METER,
    VIEW_NOX, VIEW_PUBLISHER, VIEW_PURCHASE, VIEW_RECEIVE, VIEW_RECOVER, VIEW_REMOVE, VIEW_RESTORE,
    VIEW_SEND, VIEW_SETTINGS, VIEW_SHIELD,
};

pub(super) fn go(state: &mut State, view: u8) -> EventOutcome {
    state.focus.selected = None;
    state.view = view;
    state.scroll = 0;
    state.failure = None;
    state.unsigned = None;
    state.history.asked = false;
    EventOutcome::Repaint
}

pub fn etna_click(state: &mut State, x: u32, y: u32) -> EventOutcome {
    state.focus.selected = None;
    match at(x, y) {
        Some(press) => pressed(state, press),
        None => EventOutcome::Idle,
    }
}

/// A press of a control on the screen on show, by pointer or by key
/// (focus_key.rs): the same guards, the same handler.
pub(super) fn pressed(state: &mut State, press: Press) -> EventOutcome {
    if state.locked {
        if press == Press::Footer(0) {
            return super::locking::lock::unlock(state);
        }
        return EventOutcome::Idle;
    }
    if state.keys.backup_active {
        if press != Press::Footer(0) {
            return EventOutcome::Idle;
        }
        return super::custody::backup::confirm_backup(state);
    }
    if state.vault.unfinished {
        return super::etna_click_views::unfinished(state, press);
    }
    super::hold_sign::begin(state, Some(press)).unwrap_or_else(|| act(state, press))
}

/// What `press` does: at once, or once its hold ended (hold_sign.rs). Only
/// those two call it, so no press that signs comes here unheld.
pub(super) fn act(state: &mut State, press: Press) -> EventOutcome {
    if let Some(out) = super::side_click::column(state, press) {
        return out;
    }
    match state.view {
        VIEW_IMPORT | VIEW_RECOVER | VIEW_EXPORT => screen::custody::click::click(state, press),
        VIEW_SETTINGS => screen::settings::click::click(state, press),
        VIEW_RESTORE => crate::wallet::backup::restore_press::click(state, press),
        VIEW_BACKUP => crate::wallet::backup::press::click(state, press),
        VIEW_ACCOUNTS if state.acct.address_ready => screen::accounts::click::click(state, press),
        _ if !state.acct.address_ready => welcome(state, press),
        VIEW_REMOVE => crate::wallet::remove::press::click(state, press),
        VIEW_ACTIVITY => screen::side::activity_press::click(state, press),
        VIEW_SHIELD => screen::shield::click::click(state, press),
        VIEW_METER => screen::meter::click::click(state, press),
        VIEW_PUBLISHER => screen::publisher::click::click(state, press),
        VIEW_PURCHASE => screen::purchase::click(state, press),
        VIEW_SEND => screen::pay::click::click(state, press),
        VIEW_NOX => screen::stake::click::click(state, press),
        VIEW_RECEIVE => receive(state, press),
        _ => home(state, press),
    }
}
