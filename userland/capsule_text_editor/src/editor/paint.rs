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
use super::layout::{body_px, gutter_px, gutter_w, line_height, pad_top, text_left, wrap_cols};
use super::position_at::position_at;
use super::state::State;
use super::theme;

#[path = "paint_marks.rs"]
mod marks;
use marks::fmt_u32;

#[path = "paint_body.rs"]
mod body;
use body::paint_body;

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

fn paint_current_line(state: &State, fb: &mut PaintBuffer, caret_line: u32) {
    // The switch in Settings, Editing. It was drawn and ignored before: the
    // band was painted whatever the panel said.
    if !super::settings::live::highlight_current_line() {
        return;
    }
    if state.sel_range().is_none() && in_view(state, caret_line) {
        let x = state.pane_x + gutter_w();
        fb.fill_rect(
            x,
            row_top(state, caret_line),
            state.pane_w - gutter_w(),
            line_height(state.font_scale),
            theme::active().current_line,
        );
    }
}

fn paint_gutter(state: &State, fb: &mut PaintBuffer, caret_line: u32) {
    let th = theme::active();
    fb.fill_rect(state.pane_x, state.pane_y, gutter_w(), state.pane_h, th.gutter_bg);
    let (gpx, k) = (gutter_px(state.font_scale), scale());
    let lh = line_height(state.font_scale);
    for row in 0..state.visible_rows {
        let ln = state.scroll_line + row + 1;
        let mut buf = [0u8; 10];
        let n = fmt_u32(ln, &mut buf);
        let s = core::str::from_utf8(&buf[..n]).unwrap_or("");
        let nw = fb.measure_ttf(s, gpx).max(0) as u32;
        let x = state.pane_x + gutter_w().saturating_sub(nw + k.px(12));
        let color = if ln == caret_line + 1 { th.gutter_cur } else { th.gutter_fg };
        let y = (state.pane_y + pad_top() + row * lh + k.px(4)) as i32;
        let _ = fb.text_ttf(x as i32, y, s, color, gpx);
    }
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
