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

//! The keys card, F1 in the world: every key the world takes, in a small
//! board at the lower right, above the walkthrough's strip while that
//! shows. F1 again or Esc closes it.

use nonos_app_skeleton::PaintBuffer;

use super::guide::Guide;
use super::text::{text, Ink};
use crate::paint::metrics::Metrics;

const ROWS: [(&[u8], &[u8]); 6] = [
    (b"left, right, A D", b"run along the street"),
    (b"E, up, W", b"use what is here"),
    (b"Ctrl+`", b"the console, and back"),
    (b"any other key", b"typed at the prompt"),
    (b"Esc", b"close, or skip the walkthrough"),
    (b"F1", b"this card"),
];

impl Guide {
    pub fn paint_card(&self, fb: &mut PaintBuffer, font_scale: u32) {
        if !self.card {
            return;
        }
        let m = Metrics::new(fb, font_scale);
        let (cols, lines) = (52u32, ROWS.len() as u32 + 3);
        let (w, h) = (cols * m.adv, lines * m.lh);
        let under = if self.line().is_some() { m.lh * 3 } else { 0 };
        if w + 2 * m.adv > fb.width || h + under + m.lh > fb.height {
            return;
        }
        let (x0, y0) = (fb.width - w - m.adv, fb.height - under - h - m.lh / 2);
        let ink = Ink::frame(fb, (x0, y0, w, h), 2 * m.lh);
        let right = x0 + w - m.adv;
        let at = |c: u32, r: u32| (x0 + (c + 2) * m.adv, y0 + r * m.lh + m.lh / 2);
        text(fb, &m, at(0, 0), b"KEYS", ink.cyan, right);
        for (i, (key, does)) in ROWS.iter().enumerate() {
            text(fb, &m, at(0, i as u32 + 2), key, ink.cyan, right);
            text(fb, &m, at(18, i as u32 + 2), does, ink.paper, right);
        }
    }
}
