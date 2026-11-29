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

//! A pixel font for the world's few words: three pixels wide and five
//! tall, drawn into the picture as its pixels are, on a box of ink so it
//! reads over anything. Lower case is drawn as capitals; a character
//! without a glyph is a blank.

use crate::Renderer;

/// The box of ink behind the words.
const INK: [u8; 3] = [20, 12, 16];

#[path = "font_glyphs.rs"]
mod glyphs;
use glyphs::glyph;

impl Renderer {
    /// `text` centred on pixel column `x`, its top on pixel row `y`, in
    /// `ink`, with a pixel of ink box around it.
    pub(crate) fn print(&mut self, x: i64, y: i64, text: &[u8], ink: [u8; 3]) {
        let w = text.len() as i64 * 4 + 1;
        self.print_in(x - w / 2, y, text, ink, (i64::MIN, i64::MAX));
    }

    /// `text` with its left edge on pixel column `x0`, drawn only between
    /// columns `clip.0` and `clip.1`, exclusive: words in a window.
    pub(crate) fn print_in(
        &mut self,
        x0: i64,
        y: i64,
        text: &[u8],
        ink: [u8; 3],
        clip: (i64, i64),
    ) {
        let w = text.len() as i64 * 4 + 1;
        for dy in -1..6 {
            for dx in clip.0.saturating_sub(x0).max(0)..w.min(clip.1.saturating_sub(x0)) {
                let (col, row) = ((dx - 1).rem_euclid(4), dy);
                let ch = text.get(((dx - 1) / 4) as usize).copied().unwrap_or(b' ');
                let lit = dx >= 1
                    && col < 3
                    && (0..5).contains(&row)
                    && glyph(ch) >> (row * 3 + col) & 1 == 1;
                self.canvas.dot(x0 + dx, y + dy, if lit { ink } else { INK });
            }
        }
    }
}
