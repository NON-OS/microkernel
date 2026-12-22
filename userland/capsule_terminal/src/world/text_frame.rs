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

//! The board a panel is drawn on (`super::Ink`).

use nonos_app_skeleton::PaintBuffer;

use super::Ink;
use crate::world::palette::{BAND, CYAN, DIM, FACE, HEAD, INK, PAPER};

impl Ink {
    /// Draw the board at `(x, y, w, h)` and give its colours: a soft shadow
    /// under it, a deep ink face, a double hairline frame with the brand's
    /// cyan at the corners, and, `head` pixels down when not 0, a rule
    /// under the board's title.
    pub fn frame(fb: &mut PaintBuffer, (x, y, w, h): (u32, u32, u32, u32), head: u32) -> Ink {
        let ink = Ink { cyan: CYAN, paper: PAPER, dim: DIM, band: BAND };
        if w < 32 || h < 32 {
            fb.fill_rect(x, y, w, h, INK);
            return ink;
        }
        fb.shadow_round(x, y, w, h, 8, 18, 0xb000_0000);
        fb.fill_round(x, y, w, h, 8, FACE);
        if head > 6 {
            fb.gradient_v(x + 5, y + 5, w - 10, head - 5, HEAD, FACE);
            fb.fill_rect(x + 14, y + head, w - 28, 1, 0xff1f_4f57);
            fb.fill_rect(x + 9, y + head - 1, 3, 3, ink.cyan);
        }
        fb.stroke_round(x, y, w, h, 8, 1, 0xff1c_3f46);
        fb.stroke_round(x + 4, y + 4, w - 8, h - 8, 5, 1, 0xff15_2e34);
        // A bracket at each corner, on the inner frame.
        let (l, t) = (14, 2);
        let (x1, y1) = (x + w - 4 - l, y + h - 4 - t);
        for (cx, cy) in [(x + 4, y + 4), (x1, y + 4), (x + 4, y1), (x1, y1)] {
            fb.fill_rect(cx, cy, l, t, ink.cyan);
        }
        let (x1, y1) = (x + w - 4 - t, y + h - 4 - l);
        for (cx, cy) in [(x + 4, y + 4), (x1, y + 4), (x + 4, y1), (x1, y1)] {
            fb.fill_rect(cx, cy, t, l, ink.cyan);
        }
        ink
    }
}
