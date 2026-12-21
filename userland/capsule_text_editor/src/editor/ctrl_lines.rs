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
//! The ink of the duration beside a command block.
//! The line keys: comment or uncomment, duplicate, delete.

use nonos_app_skeleton::EventOutcome;

use super::super::state::State;

// Ctrl+/ comments or uncomments the caret line or the selected lines.
pub(super) fn comment(state: &mut State) -> EventOutcome {
    if state.toggle_comment() {
        let rows = state.visible_rows;
        super::super::follow_caret::follow_caret(state, rows);
        state.status = b"edited";
        EventOutcome::Repaint
    } else {
        EventOutcome::Idle
    }
}

// Ctrl+D duplicates the caret line; Ctrl+Shift+K deletes it. Both follow the
// caret to where it lands and mark the buffer edited.
pub(super) fn line_edit(state: &mut State, delete: bool) -> EventOutcome {
    let changed = if delete { state.delete_line() } else { state.duplicate_line() };
    if changed {
        let rows = state.visible_rows;
        super::super::follow_caret::follow_caret(state, rows);
        state.status = b"edited";
        EventOutcome::Repaint
    } else {
        EventOutcome::Idle
    }
}
