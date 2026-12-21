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
//! The pointer in the code pane: a press starts (or, with Shift, extends) a
//! selection at the click, dragging extends it, release ends the drag, and
//! two quick presses in the same spot select the word under them.

use nonos_app_skeleton::{EventOutcome, InputEvent, InputKind, MOD_SHIFT};

use super::super::click_caret::click_caret;
use super::super::follow_caret::follow_caret;
use super::super::state::State;

/// What a pointer event does to the pane, or None for any other event.
pub(super) fn on_pointer(state: &mut State, event: &InputEvent) -> Option<EventOutcome> {
    let (rows, shift) = (state.visible_rows, event.flags & MOD_SHIFT != 0);
    if event.kind == InputKind::ButtonDown {
        let double = event.timestamp_ns.saturating_sub(state.last_click_ns) < 400_000_000
            && (event.x - state.last_click_x).abs() <= 3
            && (event.y - state.last_click_y).abs() <= 3;
        state.last_click_ns = event.timestamp_ns;
        state.last_click_x = event.x;
        state.last_click_y = event.y;
        if shift {
            state.begin_sel();
            click_caret(state, event.x, event.y);
        } else {
            click_caret(state, event.x, event.y);
            state.anchor_at_caret();
            if double {
                state.select_word();
            }
        }
        state.selecting = !double;
        follow_caret(state, rows);
        return Some(EventOutcome::Repaint);
    }
    if event.kind == InputKind::PointerAbs && state.selecting {
        click_caret(state, event.x, event.y);
        follow_caret(state, rows);
        return Some(EventOutcome::Repaint);
    }
    if event.kind == InputKind::ButtonUp {
        state.selecting = false;
        return Some(EventOutcome::Idle);
    }
    None
}
