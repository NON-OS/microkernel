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

//! The panel drawn over the world: an ink board with a cyan frame, the
//! title in cyan and the numbers in paper, at the shell's own text size so
//! it reads as text and not as part of the scene.

use nonos_app_skeleton::PaintBuffer;

use super::Panel;
use crate::paint::metrics::Metrics;
use crate::paint::vt::cell::glyph;

const INK: u32 = 0xff0a_0b0d;
const CYAN: u32 = 0xff66_ffff;
const PAPER: u32 = 0xffe2_e8ef;
/// Paper at half strength, for the closing hint.
const DIM: u32 = 0xff76_797e;
/// Cells of margin inside the frame, across and down.
const PAD: (u32, u32) = (2, 1);

impl Panel {
    pub fn paint(&self, fb: &mut PaintBuffer, font_scale: u32) {
        if !self.open || self.lines.is_empty() {
            return;
        }
        let m = Metrics::new(fb, font_scale);
        let wide = self.lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as u32;
        let (w, h) = ((wide + 2 * PAD.0) * m.adv, (self.lines.len() as u32 + 2 + 2 * PAD.1) * m.lh);
        let (w, h) = (w.min(fb.width), h.min(fb.height));
        let (x0, y0) = ((fb.width - w) / 2, (fb.height - h) / 4);
        fb.fill_rect(x0, y0, w, h, INK);
        for (x, y, rw, rh) in
            [(x0, y0, w, 2), (x0, y0 + h - 2, w, 2), (x0, y0, 2, h), (x0 + w - 2, y0, 2, h)]
        {
            fb.fill_rect(x, y, rw, rh, CYAN);
        }
        let hint = ["E or Esc to close"];
        let rows = self.lines.iter().map(|l| l.as_str()).chain([""]).chain(hint);
        for (row, line) in rows.enumerate() {
            let colour = match row {
                0 => CYAN,
                r if r == self.lines.len() + 1 => DIM,
                _ => PAPER,
            };
            let y = y0 + (PAD.1 + row as u32) * m.lh;
            for (col, ch) in line.chars().enumerate() {
                let x = x0 + (PAD.0 + col as u32) * m.adv;
                if x + m.adv > x0 + w || y + m.lh > y0 + h {
                    break;
                }
                glyph(fb, x, y, ch, colour, m.px);
                if row == 0 {
                    glyph(fb, x + 1, y, ch, colour, m.px);
                }
            }
        }
    }
}
