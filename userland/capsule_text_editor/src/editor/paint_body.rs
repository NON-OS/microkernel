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
//! The code pane's text: each glyph in its syntax colour, the selection under
//! it with its text in the text colour, and the invisibles when shown (paint).

use nonos_app_skeleton::PaintBuffer;

use super::super::highlight;
use super::super::layout::{body_px, line_height, text_left};
use super::super::state::State;
use super::super::theme;

use super::marks::paint_invisible;
use super::row_top;

pub(super) fn paint_body(state: &State, fb: &mut PaintBuffer, adv: u32) {
    let invisibles = super::super::settings::live::show_invisibles();
    let px = body_px(state.font_scale);
    let lh = line_height(state.font_scale);
    let toks =
        super::super::language::tokens(&state.path[..state.path_len], &state.buf[..state.len]);
    let sel = state.sel_range();
    let text = core::str::from_utf8(&state.buf[..state.len]).unwrap_or("");
    let left = text_left(state.pane_x);
    let mut col = 0u32;
    let mut line = 0u32;
    let mut chbuf = [0u8; 4];
    let th = theme::active();
    for (bi, ch) in text.char_indices() {
        if ch == '\n' || col == state.wrap_cols {
            line += 1;
            col = 0;
            if ch == '\n' {
                continue;
            }
        }
        if line < state.scroll_line {
            col += 1;
            continue;
        }
        if line >= state.scroll_line + state.visible_rows {
            break;
        }
        let ty = row_top(state, line);
        let x = left + col * adv;
        let picked = sel.is_some_and(|(s, e)| bi >= s && bi < e);
        if picked {
            fb.fill_rect(x, ty, adv, lh, th.selection);
        }
        if ch > ' ' && ch != '\u{7f}' {
            let tok = toks.get(bi).copied().unwrap_or(highlight::Tok::Text);
            let color = if picked { th.foreground } else { highlight::color(&th, tok) };
            let s = ch.encode_utf8(&mut chbuf);
            let _ = fb.text_ttf_mono(x as i32, ty as i32, s, color, px);
        } else if invisibles {
            paint_invisible(fb, ch, x, ty, adv, lh, th.disabled);
        }
        col += 1;
    }
}
