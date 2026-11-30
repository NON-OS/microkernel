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

//! The walkthrough's strip along the foot of the window: an ink band under
//! a cyan rule, the step's number in cyan, its two lines in paper, and how
//! to skip it, dim, at the right. It is drawn at the shell's text size.

use nonos_app_skeleton::PaintBuffer;

use super::guide::Guide;
use crate::paint::metrics::Metrics;
use crate::paint::vt::cell::glyph;

const INK: u32 = 0xff0a_0b0d;
const CYAN: u32 = 0xff66_ffff;
const PAPER: u32 = 0xffe2_e8ef;
const DIM: u32 = 0xff76_797e;
const SKIP: &str = "Esc skips";

fn text(fb: &mut PaintBuffer, m: &Metrics, (x, y): (u32, u32), s: &str, argb: u32) {
    for (i, ch) in s.chars().enumerate() {
        let cx = x + i as u32 * m.adv;
        if cx + m.adv > fb.width {
            return;
        }
        glyph(fb, cx, y, ch, argb, m.px);
    }
}

impl Guide {
    pub fn paint(&self, fb: &mut PaintBuffer, font_scale: u32) {
        let Some((first, second, n)) = self.line() else { return };
        let m = Metrics::new(fb, font_scale);
        let h = (m.lh * 3).min(fb.height);
        let y0 = fb.height - h;
        fb.fill_rect(0, y0, fb.width, h, INK);
        fb.fill_rect(0, y0, fb.width, 2, CYAN);
        let left = m.adv * 2;
        let num = [b'0' + n, b'/', b'3'];
        text(fb, &m, (left, y0 + m.lh / 2), core::str::from_utf8(&num).unwrap_or(""), CYAN);
        let body = left + m.adv * 5;
        text(fb, &m, (body, y0 + m.lh / 2), first, PAPER);
        text(fb, &m, (body, y0 + m.lh * 3 / 2), second, PAPER);
        let skip_x = fb.width.saturating_sub(m.adv * (SKIP.len() as u32 + 2));
        if skip_x > body + m.adv * second.len() as u32 {
            text(fb, &m, (skip_x, y0 + m.lh * 3 / 2), SKIP, DIM);
        }
    }
}
