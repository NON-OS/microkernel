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

//! The counter over the world: the keeper's words in the keeper's amber,
//! the shelf down the page with each listing's standing in the colour
//! `market list` gives it, and the keys at the foot.

use nonos_app_skeleton::PaintBuffer;

use super::Shop;
use crate::paint::metrics::Metrics;
use crate::world::palette::{AMBER, GOLD, GREEN, RED};
use crate::world::text::{text, Ink};

const KEYS: &[u8] = b"up down pick   Enter write the order at the console   Esc step back";

fn tone(standing: &str, ink: &Ink) -> u32 {
    match standing {
        "installed" => GREEN,
        "ready" => ink.cyan,
        "installing" | "removing" => GOLD,
        "failed" => RED,
        _ => ink.dim,
    }
}

impl Shop {
    /// `foot`: the height the walkthrough's strip keeps at the bottom.
    pub fn paint(&self, fb: &mut PaintBuffer, font_scale: u32, foot: u32) {
        let m = Metrics::new(fb, font_scale);
        let cols = (fb.width / m.adv).saturating_sub(4).min(96);
        let room = fb.height.saturating_sub(foot);
        let lines = (room / m.lh).saturating_sub(2).min(24);
        if !self.open || cols < 30 || lines < 10 {
            return;
        }
        // Half a line above the title and below the keys, inside the frame.
        let (w, h) = (cols * m.adv, (lines + 1) * m.lh);
        let (x0, y0) = ((fb.width - w) / 2, room.saturating_sub(h) / 2);
        let ink = Ink::frame(fb, (x0, y0, w, h), 3 * m.lh);
        let at = |c: u32, r: u32| (x0 + (c + 2) * m.adv, y0 + r * m.lh + m.lh / 2);
        let right = x0 + w - 2 * m.adv;
        text(fb, &m, at(0, 0), b"THE MARKET", ink.cyan, right);
        text(fb, &m, at(0, 1), self.greeting().as_bytes(), AMBER, right);
        let shown = (lines - 6) as usize;
        let first = self.row.saturating_sub(shown - 1);
        let wide = self.wares.iter().map(|x| x.id.len()).max().unwrap_or(0) as u32 + 2;
        for (i, ware) in self.wares.iter().enumerate().skip(first).take(shown) {
            let (y, picked) = (3 + (i - first) as u32, i == self.row);
            if picked {
                fb.fill_rect(x0 + m.adv, at(0, y).1, w - 2 * m.adv, m.lh, ink.band);
            }
            text(fb, &m, at(0, y), &ware.id, if picked { ink.cyan } else { ink.paper }, right);
            text(fb, &m, at(wide, y), &ware.name, ink.paper, right);
            let tag = alloc::format!("[{}]", ware.standing);
            let c = cols.saturating_sub(4 + tag.len() as u32);
            text(fb, &m, at(c, y), tag.as_bytes(), tone(ware.standing, &ink), right);
        }
        text(fb, &m, at(0, lines - 2), self.remark().as_bytes(), AMBER, right);
        text(fb, &m, at(0, lines - 1), KEYS, ink.dim, right);
    }
}
