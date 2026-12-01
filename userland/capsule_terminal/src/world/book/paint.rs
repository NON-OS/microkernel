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

//! The almanac open over the world: the chapters across the top, the
//! chapter's commands down the page with the known ones marked, and what
//! the picked command does beneath, all at the shell's own text size.

use nonos_app_skeleton::PaintBuffer;

use super::Book;
use crate::paint::metrics::Metrics;
use crate::world::text::{text, Ink};

const KEYS: &[u8] = b"<- -> chapter   up down command   Enter use it at the console   Esc close";

impl Book {
    /// `foot`: the height the walkthrough's strip keeps at the bottom.
    pub fn paint(&self, fb: &mut PaintBuffer, font_scale: u32, foot: u32) {
        if !self.open {
            return;
        }
        let m = Metrics::new(fb, font_scale);
        let cols = (fb.width / m.adv).saturating_sub(4).min(96);
        let room = fb.height.saturating_sub(foot);
        let lines = (room / m.lh).saturating_sub(2).min(30);
        if cols < 30 || lines < 12 {
            return;
        }
        // Half a line above the title and below the keys, inside the frame.
        let (w, h) = (cols * m.adv, (lines + 1) * m.lh);
        let (x0, y0) = ((fb.width - w) / 2, room.saturating_sub(h) / 2);
        let ink = Ink::frame(fb, (x0, y0, w, h), 3 * m.lh);
        let at = |c: u32, r: u32| (x0 + (c + 2) * m.adv, y0 + r * m.lh + m.lh / 2);
        let right = x0 + w - 2 * m.adv;
        self.head(fb, &m, &ink, (x0, y0, cols), right);
        let rows = self.rows();
        let shown = (lines - 8) as usize;
        let first = self.row.saturating_sub(shown - 1);
        for (i, r) in rows.iter().enumerate().skip(first).take(shown) {
            let y = 3 + (i - first) as u32;
            let picked = i == self.row;
            if picked {
                fb.fill_rect(x0 + m.adv, at(0, y).1, w - 2 * m.adv, m.lh, ink.band);
            }
            let mark: &[u8] = if self.is_known(r.0) { b"*" } else { b"." };
            text(fb, &m, at(0, y), mark, if picked { ink.cyan } else { ink.dim }, right);
            text(fb, &m, at(2, y), r.1, if picked { ink.cyan } else { ink.paper }, right);
        }
        if let Some(r) = rows.get(self.row) {
            let y = at(0, lines - 4).1;
            let wrap = (cols - 4) as usize;
            for (k, part) in r.2.chunks(wrap).take(2).enumerate() {
                text(fb, &m, (at(0, 0).0, y + k as u32 * m.lh), part, ink.paper, right);
            }
        }
        text(fb, &m, at(0, lines - 1), KEYS, ink.dim, right);
    }
}
