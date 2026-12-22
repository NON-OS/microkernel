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

//! Paint the code pane: the line-number gutter, the current-line band, crisp
//! monospace text in syntax colours, selected text in the text colour (the one
//! ink that reads on the selection in every theme), and the caret.
//! Everything is drawn relative to the pane rectangle the shell assigns, so the
//! editor sits to the right of the sidebar and below the tab strip.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;

use super::clamp_scroll::clamp_scroll;
use super::layout::{body_px, line_height, pad_top, text_left, wrap_cols};
use super::position_at::position_at;
use super::state::State;
use super::theme;

#[path = "paint_marks.rs"]
mod marks;

#[path = "paint_body.rs"]
mod body;
use body::paint_body;

#[path = "paint_lines.rs"]
mod lines;
use lines::{paint_current_line, paint_gutter};

pub(super) fn paint_document(state: &mut State, fb: &mut PaintBuffer) {
    if state.mode == super::mode::Mode::Document {
        super::canvas::paint_document(state, fb);
        return;
    }
    let px = body_px(state.font_scale);
    let lh = line_height(state.font_scale);
    let adv = fb.measure_ttf_mono("M", px).max(1) as u32;
    state.glyph_advance = adv;
    state.visible_rows = (state.pane_h / lh).max(1);
    state.wrap_cols = wrap_cols(state.pane_w, adv);
    clamp_scroll(state, state.visible_rows);
    state.caret = state.caret.min(state.len);

    let (caret_line, caret_col) =
        position_at(&state.buf[..state.len], state.wrap_cols, state.caret);

    fb.fill_rect(
        state.pane_x,
        state.pane_y,
        state.pane_w,
        state.pane_h,
        theme::active().background,
    );
    paint_current_line(state, fb, caret_line);
    paint_gutter(state, fb, caret_line);
    paint_body(state, fb, adv);
    paint_caret(state, fb, adv, caret_line, caret_col);
}

// The caret line and column, for the status bar; assumes wrap_cols is set,
// which paint_document does before the shell asks for this.
pub(super) fn caret_position(state: &State) -> (u32, u32) {
    position_at(&state.buf[..state.len], state.wrap_cols, state.caret)
}

fn in_view(state: &State, line: u32) -> bool {
    line >= state.scroll_line && line < state.scroll_line + state.visible_rows
}

fn row_top(state: &State, line: u32) -> u32 {
    state.pane_y + pad_top() + (line - state.scroll_line) * line_height(state.font_scale)
}

fn paint_caret(state: &State, fb: &mut PaintBuffer, adv: u32, caret_line: u32, caret_col: u32) {
    if in_view(state, caret_line) {
        let x = text_left(state.pane_x) + caret_col * adv;
        fb.fill_rect(
            x,
            row_top(state, caret_line),
            scale().px(2),
            line_height(state.font_scale),
            theme::active().caret,
        );
    }
}
