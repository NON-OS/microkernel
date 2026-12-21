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
//! A doubled line (DECDWL, DECDHL): each character across two cells. A
//! double-width line draws it at its size in the middle of the pair; the
//! two halves of double height draw it at twice the size, each line keeping
//! its own half of the glyph, so the top and bottom rows read as one.

use nonos_app_skeleton::PaintBuffer;
use nonos_vt::line::LineSize;
use nonos_vt::Line;

use super::area::{Frame, Shade, OPAQUE};
use super::fill::{background, shaded};

pub(super) fn draw_doubled(
    f: &Frame,
    fb: &mut PaintBuffer,
    line: &Line,
    abs: u64,
    y: u32,
    s: Shade,
) {
    let (m, pair) = (f.m, 2 * f.m.adv);
    for col in 0..line.size.columns(f.vt.cols()) {
        let x = f.area.x + col as u32 * pair;
        if x + pair > f.area.max_x {
            break;
        }
        let cell = line.cell(col);
        let (fg, bg) = f.vt.cell_colors(&cell);
        if let Some(bg) = background(f, &cell, bg, abs, col, s) {
            fb.fill_rect(x, y, pair, m.lh, bg);
        }
        let fg = OPAQUE | if shaded(s, abs, col) { f.t.fg } else { fg };
        let ch = cell.ch;
        if ch == ' ' || ch == '\u{a0}' || ch.is_control() {
            continue;
        }
        let mut buf = [0u8; 4];
        let text = ch.encode_utf8(&mut buf);
        let mut band = fb.sub(x, y, pair, m.lh);
        let _ = match line.size {
            LineSize::TallTop => band.text_ttf_mono(0, 0, text, fg, 2.0 * m.px),
            LineSize::TallBottom => band.text_ttf_mono(0, -(m.lh as i32), text, fg, 2.0 * m.px),
            _ => band.text_ttf_mono((m.adv / 2) as i32, 0, text, fg, m.px),
        };
    }
}
