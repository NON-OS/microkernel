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

//! The presses of Notes, the home of the depth 26 pool (side/notes.rs):
//! prove again a transfer that reverted, insert what waits in the queue, or
//! read the pool again.

use nonos_app_skeleton::EventOutcome;

use crate::wallet::screen::side::notes::pending;
use crate::wallet::state::State;

/// Insert proves what waits into the tree; the other press reads the pool
/// again. Neither while a job runs.
pub fn footer(state: &mut State, n: u8) -> EventOutcome {
    if state.shield_ui.waiting.is_some() {
        return EventOutcome::Idle;
    }
    state.shield_ui.failure = None;
    state.shield_ui.news = None;
    match n {
        0 if state.shield_ui.again.is_some() => crate::wallet::shield::pool_spend::again(state),
        0 if pending(state) => crate::wallet::shield::pool_spend::insert(state),
        0 => return EventOutcome::Idle,
        _ => crate::wallet::shield::pool_open::ensure(state),
    }
    EventOutcome::Repaint
}
