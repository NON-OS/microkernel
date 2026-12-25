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
//! A join's step on serial, once each time it changes, as the Last join row
//! shows it: `[SETTINGS] Wi-Fi: Last join: No answer. None in 30 seconds;
//! turn Wi-Fi off and on, then retry`. A boot check reads a stuck join here,
//! and a screen reader is to be given these words, whatever page is open.

use nonos_app_skeleton::log_line::{say, Line};

use super::join_step::{step_note, step_value, JoinStep};
use crate::settings::state::State;
use crate::settings::ui::live_wifi::now_step;

/// `[SETTINGS] Wi-Fi: Last join: <step>. <what happens now, or what to do>`.
pub fn line(step: JoinStep) -> Line {
    let l = Line::new(b"SETTINGS").text(b"Wi-Fi: Last join: ").text(step_value(step).as_bytes());
    match step_note(step) {
        Some(note) => l.text(b". ").text(note.as_bytes()),
        None => l,
    }
}

/// The step now, when it is not the one last said; and keeps it as said.
pub fn news(state: &mut State) -> Option<JoinStep> {
    let now = now_step(state);
    if now == state.wifi.said_step {
        return None;
    }
    state.wifi.said_step = now;
    now
}

/// Says the step on serial when it changed since it was last said.
pub fn say_step(state: &mut State) {
    if let Some(step) = news(state) {
        let _ = say(&line(step));
    }
}
