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

//! Text and boards drawn over the world by its panels: one glyph a cell at
//! the shell's text size, clipped at a right edge, and an ink board framed
//! as a game's panel is. The colours are the brand's.

use nonos_app_skeleton::PaintBuffer;

use crate::paint::metrics::Metrics;
use crate::paint::vt::cell::glyph;

/// The colours a board is drawn in.
pub struct Ink {
    pub cyan: u32,
    pub paper: u32,
    pub dim: u32,
    /// The band under a picked row.
    pub band: u32,
}

#[path = "text_frame.rs"]
mod frame;

/// `s` from `(x, y)`, one cell a byte, stopping before `right`.
pub fn text(
    fb: &mut PaintBuffer,
    m: &Metrics,
    (x, y): (u32, u32),
    s: &[u8],
    argb: u32,
    right: u32,
) {
    for (i, b) in s.iter().enumerate() {
        let cx = x + i as u32 * m.adv;
        if cx + m.adv > right {
            return;
        }
        glyph(fb, cx, y, *b as char, argb, m.px);
    }
}
