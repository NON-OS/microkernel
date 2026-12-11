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

//! The pointer.

use nonos_app_skeleton::EventOutcome;

use super::state::{State, TABS};
use super::ui::hover::target_at;
use super::ui::target::Target;

/// The tab strip first, then the list, by the tests the hover names its
/// target with, so a click acts on what the pointer lit.
pub fn on_click(state: &mut State, x: i32, y: i32) -> EventOutcome {
    // A review being written holds the selection: Enter posts what is shown
    // and Esc drops it, and no click acts on another app or removes this one.
    if state.draft.is_some() {
        return EventOutcome::Idle;
    }
    match target_at(state, x, y) {
        Target::Tab(i) if state.set_tab(TABS[i]) => EventOutcome::Repaint,
        Target::Tab(_) | Target::None => EventOutcome::Idle,
        card => super::event_rows::on_list_click(state, card),
    }
}
