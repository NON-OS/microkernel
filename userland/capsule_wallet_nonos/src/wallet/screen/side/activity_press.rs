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

//! The presses on Activity: read token payments from the chain, or stop,
//! and forget the history, at the second press.

use nonos_app_skeleton::EventOutcome;

use crate::wallet::history::reading;
use crate::wallet::screen::hits::Press;
use crate::wallet::state::State;

const SURE: &str = "Every row goes, here and on the disk, and cannot be brought back. No money \
    moves. A payment still on its way stays until it settles. Press Forget the history again \
    to go on.";
const NOT_DONE: &str = "The disk did not take the change, so the history is still there. Try \
    again in a moment.";

pub fn click(state: &mut State, press: Press) -> EventOutcome {
    match press {
        Press::Footer(0) if state.history.asked => {
            state.history.asked = false;
            let gone = crate::wallet::history::forget(state);
            state.failure = if gone { None } else { Some(NOT_DONE) };
        }
        Press::Footer(0) => {
            state.history.asked = true;
            state.failure = Some(SURE);
        }
        Press::Footer(1) if reading::on(state) => state.history.reading = None,
        Press::Footer(1) => reading::start(state),
        Press::Dismiss => {
            state.history.asked = false;
            state.failure = None;
        }
        _ => return EventOutcome::Idle,
    }
    EventOutcome::Repaint
}
