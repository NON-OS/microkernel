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

//! A key, given first to whatever owns the keyboard: the backup words, a
//! key screen, a field on the screen on show. Only what none of them takes
//! moves between screens; Enter that moves value is held (hold_sign.rs).

use nonos_app_skeleton::{EventOutcome, KEY_ENTER, KEY_ESC};

use crate::wallet::screen;
use crate::wallet::state::{State, VIEW_SWAP};

pub fn on_key(state: &mut State, code: u32) -> EventOutcome {
    if !screen::hits::complete() {
        return EventOutcome::Repaint;
    }
    if state.locked {
        if code == KEY_ENTER {
            return super::locking::lock::unlock(state);
        }
        return EventOutcome::Idle;
    }
    // The backup words own input until confirmed written down, by Enter.
    if state.keys.backup_active {
        if code == KEY_ENTER {
            return super::custody::backup::confirm_backup(state);
        }
        return EventOutcome::Idle;
    }
    /* Enter repeats while it is held down; the hold it began goes on. */
    if code == KEY_ENTER && state.holding.is_some() {
        return EventOutcome::Idle;
    }
    if let Some(out) = super::focus_key::first(state, code) {
        return out;
    }
    /* Before a wallet is finished only the buttons on screen answer. */
    if state.vault.unfinished || state.vault.making.is_some_and(|m| m.running) {
        return super::focus_key::last(state, code).unwrap_or(EventOutcome::Idle);
    }
    if let Some(out) = (code == KEY_ENTER).then(|| super::hold_sign::begin(state, None)).flatten() {
        return out;
    }
    if state.view == crate::wallet::state::VIEW_BACKUP {
        if let Some(out) = crate::wallet::backup::press::key(state, code) {
            return out;
        }
    }
    if state.view == crate::wallet::state::VIEW_RESTORE {
        if let Some(out) = crate::wallet::backup::restore_press::key(state, code) {
            return out;
        }
    }
    if let Some(out) = screen::custody::click::key(state, code) {
        return out;
    }
    if let Some(out) = super::etna_scroll::scroll_key(state, code) {
        return out;
    }
    if let Some(out) = screen::shield::key::key(state, code) {
        return out;
    }
    if let Some(out) = screen::meter::key::key(state, code) {
        return out;
    }
    if let Some(out) = screen::publisher::key::key(state, code) {
        return out;
    }
    if let Some(out) = screen::pay::key::key(state, code) {
        return out;
    }
    if let Some(out) = screen::stake::click::key(state, code) {
        return out;
    }
    let swap = state.view == VIEW_SWAP;
    if let Some(out) = swap.then(|| super::swap::swap_input::swap_input(state, code)).flatten() {
        return out;
    }
    if let Some(out) = super::focus_key::last(state, code) {
        return out;
    }
    if code == KEY_ESC {
        return super::escape::escape(state);
    }
    if let Some(out) = super::receive_key::key(state, code) {
        return out;
    }
    if code == u32::from(b'r') || code == u32::from(b'R') {
        return super::probe::probe_tick::probe_kick(state);
    }
    EventOutcome::Idle
}
