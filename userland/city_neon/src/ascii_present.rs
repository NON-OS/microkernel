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

//! The picture of the frame set in type cell by cell on the screen.

use super::ascii::{set, CELL};
use super::ascii_letters::rows as rows_of;
use super::render::Neon;

impl Neon {
    /// The picture set in type `k` times larger into `px` (`stride` words a
    /// row, `w` by `h`), its top left at (ox, oy): as `present`, in cells,
    /// with the names and agents the frame found set over them.
    pub fn present_ascii(
        &self,
        px: &mut [u32],
        stride: usize,
        (w, h): (usize, usize),
        (ox, oy): (usize, usize),
        k: usize,
    ) {
        let (k, (cw, ch)) = (k.max(1), CELL);
        let (pw, ph) = (self.g.w, self.g.h);
        let (cols, rows) = (pw.div_ceil(cw), ph.div_ceil(ch));
        let mut types = alloc::vec::Vec::with_capacity(cols * rows);
        let mut cell = alloc::vec::Vec::with_capacity(cw * ch);
        for cy in (0..ph).step_by(ch) {
            for cx in (0..pw).step_by(cw) {
                cell.clear();
                for y in cy..(cy + ch).min(ph) {
                    cell.extend_from_slice(&self.out[y * pw + cx..y * pw + (cx + cw).min(pw)]);
                }
                types.push(set(&cell));
            }
        }
        super::ascii_over::over(&mut types, cols, &self.names, &self.agents);
        // Which glyph bit each screen column of a cell shows, and each
        // the glyph row of screen row: worked once, not once a pixel.
        let shift: alloc::vec::Vec<u32> =
            (0..cw * k).map(|dx| (7 - dx * 8 / (cw * k)) as u32).collect();
        for (i, t) in types.iter().enumerate() {
            let (cx, cy) = (i % cols * cw, i / cols * ch);
            let glyph = rows_of(t.face);
            let (sw, sh) = (((cx + cw).min(pw) - cx) * k, ((cy + ch).min(ph) - cy) * k);
            let x = ox + cx * k;
            if x >= w {
                continue;
            }
            let sw = sw.min(w - x);
            let (ink, ground) = (0xFF00_0000 | t.ink, 0xFF00_0000 | t.ground);
            // Scaled up, a glyph row covers several screen rows: a row whose
            // bits are the row above's is that row copied, not worked out
            // again a pixel at a time.
            let mut above: Option<(u32, usize)> = None;
            for dy in 0..sh {
                let y = oy + cy * k + dy;
                if y >= h {
                    break;
                }
                let bits = glyph[dy * 16 / (ch * k)] as u32;
                let at = y * stride + x;
                if at + sw > px.len() {
                    break;
                }
                if let Some((was, from)) = above.filter(|&(was, _)| was == bits) {
                    px.copy_within(from..from + sw, at);
                    above = Some((was, at));
                    continue;
                }
                for (p, s) in px[at..at + sw].iter_mut().zip(&shift) {
                    *p = if bits >> s & 1 == 1 { ink } else { ground };
                }
                above = Some((bits, at));
            }
        }
    }
}
