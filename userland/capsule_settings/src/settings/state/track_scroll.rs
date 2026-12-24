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
//! The pane's scroll kept on the keyboard cursor as it moves.

use crate::settings::ui::scroll::{ensure_visible, show_cursor};

use super::model::State;
use super::view_h::view_h;

pub fn track_scroll(state: &mut State) {
    let i = state.section.index();
    state.scroll_px[i] = ensure_visible(state, state.scroll_px[i], view_h(state));
}

/// After an arrow: the row the cursor came to in view (ui/scroll.rs).
pub fn track_cursor(state: &mut State) {
    let i = state.section.index();
    state.scroll_px[i] = show_cursor(state, state.scroll_px[i], view_h(state));
}
