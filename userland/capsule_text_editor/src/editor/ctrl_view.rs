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
//! The view keys: zoom in, out and back, and the page or code view.

use nonos_app_skeleton::EventOutcome;

use super::super::layout::{MAX_SCALE, MIN_SCALE};
use super::super::mode::Mode;
use super::super::state::State;

// Step the zoom level within bounds; a no-op at the limit stays idle so the
// screen is not repainted for nothing.
pub(super) fn zoom(state: &mut State, delta: i32) -> EventOutcome {
    let next = (state.font_scale as i32 + delta).clamp(MIN_SCALE as i32, MAX_SCALE as i32) as u32;
    if next == state.font_scale {
        return EventOutcome::Idle;
    }
    state.font_scale = next;
    state.status = b"zoom";
    EventOutcome::Repaint
}

pub(super) fn zoom_reset(state: &mut State) -> EventOutcome {
    if state.font_scale == 2 {
        return EventOutcome::Idle;
    }
    state.font_scale = 2;
    state.status = b"zoom reset";
    EventOutcome::Repaint
}

/// Flip between the document view and the code view.
///
/// Both are fully built; only the choice between them was missing. Scroll is
/// reset to the caret because the two views measure lines differently and a
/// scroll offset from one is meaningless in the other.
pub(super) fn toggle_view(state: &mut State) -> EventOutcome {
    state.mode = match state.mode {
        Mode::Document => Mode::Code,
        Mode::Code => Mode::Document,
    };
    state.status = match state.mode {
        Mode::Code => b"code view",
        Mode::Document => b"page view",
    };
    // Edits made in the code view did not rebuild the pages (reflow does
    // nothing there), so the page view would open on the text as it was.
    state.reflow();
    let rows = state.visible_rows;
    super::super::follow_caret::follow_caret(state, rows);
    EventOutcome::Repaint
}
