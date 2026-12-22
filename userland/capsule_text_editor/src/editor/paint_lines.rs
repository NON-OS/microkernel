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

//! The code pane's line furniture: the gutter of line numbers, the caret's
//! number in its own colour, and the band behind the caret's line.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;

use super::super::layout::{gutter_px, gutter_w, line_height, pad_top};
use super::super::state::State;
use super::super::theme;
use super::marks::fmt_u32;
use super::{in_view, row_top};

pub(super) fn paint_current_line(state: &State, fb: &mut PaintBuffer, caret_line: u32) {
    // The switch in Settings, Editing. It was drawn and ignored before: the
    // band was painted whatever the panel said.
    if !super::super::settings::live::highlight_current_line() {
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

pub(super) fn paint_gutter(state: &State, fb: &mut PaintBuffer, caret_line: u32) {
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
