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

//! Input routing for the Settings screen: the pointer is fed to the screen's
//! controls, which act on press as the screen always has, and a key moves or
//! uses the keyboard's focus. A press lets the focus go.

use nonos_app_skeleton::{feed, EventOutcome, InputEvent};
use nonos_toolkit::widgets::{Controls, Step};

use super::focus::focus_key;
use super::pick::{act, Pick};
use super::state::set_focus_at;

pub(crate) fn settings_event(c: &mut Controls<Pick>, event: &InputEvent) -> EventOutcome {
    if event.is_key_down() {
        let moved = focus_key(event.code, event.flags);
        return if moved { EventOutcome::Repaint } else { EventOutcome::Idle };
    }
    match feed(c, event) {
        Step::Act(pick) => {
            set_focus_at(None);
            act(pick);
            EventOutcome::Repaint
        }
        Step::Repaint => EventOutcome::Repaint,
        Step::Idle => EventOutcome::Idle,
    }
}
