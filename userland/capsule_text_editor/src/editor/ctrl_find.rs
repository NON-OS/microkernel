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
//! The find keys: find, find and replace, and replace every match.

use nonos_app_skeleton::EventOutcome;

use super::super::state::State;

// Ctrl-F opens the find bar, seeding it with the current selection.
pub(super) fn open_find(state: &mut State) -> EventOutcome {
    state.find_active = true;
    if let Some((s, e)) = state.sel_range() {
        state.find_buf = alloc::string::String::from_utf8_lossy(&state.buf[s..e]).into_owned();
    }
    state.find_incremental();
    EventOutcome::Repaint
}

// Ctrl-H opens find with the replacement field focused.
pub(super) fn open_replace(state: &mut State) -> EventOutcome {
    open_find(state);
    state.replace_active = true;
    EventOutcome::Repaint
}

// Ctrl-Shift-H rewrites every match in one pass and reports the count.
pub(super) fn replace_all(state: &mut State) -> EventOutcome {
    let n = state.replace_all();
    state.status = if n > 0 { b"replaced all" } else { b"no matches" };
    let rows = state.visible_rows;
    super::super::follow_caret::follow_caret(state, rows);
    EventOutcome::Repaint
}
