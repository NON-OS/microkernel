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

//! The walkthrough's strip along the window's foot: a teal-washed band, a
//! dot a step (those reached lit), the step's two lines, and how to skip
//! it, dim, at the right; at the shell's text size.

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
    /// The height the strip takes at the window's foot, 0 when it is gone,
    /// so a panel opened over the world stands clear of it.
    pub fn foot(&self, fb: &PaintBuffer, font_scale: u32) -> u32 {
        let lh = Metrics::new(fb, font_scale).lh;
        self.line().map_or(0, |_| (lh * 3).min(fb.height))
    }

    pub fn paint(&self, fb: &mut PaintBuffer, font_scale: u32) {
        let Some((first, second, n)) = self.line() else { return };
        let m = Metrics::new(fb, font_scale);
        let h = (m.lh * 3).min(fb.height);
        let y0 = fb.height - h;
        fb.gradient_v(0, y0, fb.width, h, 0xff0f_1a20, INK);
        fb.fill_rect(0, y0, fb.width, 1, 0xff1f_4f57);
        fb.fill_rect(0, y0, fb.width / 3, 1, CYAN);
        let (left, r) = (m.adv * 2, (m.lh / 5).max(2));
        for k in 0..3u32 {
            let (cx, cy) = (left + r + k * (3 * r + 2), y0 + m.lh);
            match k < n as u32 {
                true => fb.circle(cx, cy, r, CYAN),
                false => fb.ring(cx, cy, r, 1, DIM),
            }
        }
        let body = left + 9 * r + 4 + m.adv * 2;
        text(fb, &m, (body, y0 + m.lh / 2), first, PAPER);
        text(fb, &m, (body, y0 + m.lh * 3 / 2), second, PAPER);
        let skip_x = fb.width.saturating_sub(m.adv * (SKIP.len() as u32 + 2));
        if skip_x > body + m.adv * second.len() as u32 {
            text(fb, &m, (skip_x, y0 + m.lh * 3 / 2), SKIP, DIM);
        }
    }
}
