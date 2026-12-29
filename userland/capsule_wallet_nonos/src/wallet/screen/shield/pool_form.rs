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

/*
 * The depth 26 pool's screens, all on the new frame: Notes, its home; a
 * deposit, a private payment or a withdrawal, each a form; and the call
 * proved for one of them under review as it will be signed. The pool
 * itself takes no fee, and this account sends every call itself.
 */

use nonos_app_skeleton::{EventOutcome, PaintBuffer};

use crate::wallet::look::scroll::notices_whole;
use crate::wallet::screen::side::{notes, review_private, send_private};
use crate::wallet::shield::{pool_flow, pool_place, pool_spend};
use crate::wallet::state::shield_ui::*;
use crate::wallet::state::State;

/// Whether `screen` is one of the forms, or the insert under way.
fn form(screen: u8) -> bool {
    matches!(screen, SHIELD_DEPOSIT | SHIELD_SEND | SHIELD_WITHDRAW | SHIELD_REVIEW)
}

pub fn show(state: &State, fb: &mut PaintBuffer) {
    if let Some(d) = state.shield_ui.flow.draft.as_ref() {
        return review_private::review_private(state, fb, d);
    }
    match state.shield_ui.screen {
        SHIELD_DEPOSIT | SHIELD_SEND | SHIELD_WITHDRAW => send_private::send_private(state, fb),
        _ => notes::notes(state, fb),
    }
}

pub fn footer(state: &mut State, n: u8) -> EventOutcome {
    let screen = state.shield_ui.screen;
    if !form(screen) {
        return super::pool_home::footer(state, n);
    }
    state.shield_ui.failure = None;
    match (state.shield_ui.flow.draft.is_some(), n) {
        (true, 0) => pool_flow::confirm(state),
        (true, _) => state.shield_ui.flow = Default::default(),
        (false, 0) if pool_place::stalled(state) => pool_place::resume(state),
        (false, 0) if !super::pool_review::idle(state) => return EventOutcome::Idle,
        /* The form goes on only while each of its notices is in sight whole. */
        (false, 0) if !notices_whole() => return EventOutcome::Idle,
        (false, 0) if screen == SHIELD_DEPOSIT => pool_flow::deposit(state),
        (false, 0) if screen != SHIELD_REVIEW => pool_spend::spend(state),
        _ => return EventOutcome::Idle,
    }
    EventOutcome::Repaint
}
