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

use nonos_app_skeleton::PaintBuffer;

use super::World;
use crate::paint::metrics::Metrics;

/// The ink ground, #0A0B0D, opaque.
const INK: u32 = 0xff0a_0b0d;

impl World {
    /// Fit the scene to the window at its font size and draw it: the ink
    /// ground, then one glyph a cell in the cell's own colour. Only the box
    /// `take_damage` promised when it promised one (true then), else all.
    pub fn paint(&mut self, fb: &mut PaintBuffer, font_scale: u32) -> bool {
        // The world is an image made of letters: small cells, many of them,
        // each twice as tall as it is wide so the scene's samples are
        // square. Zooming the shell's text zooms the world with it.
        let px = 7.0 + font_scale as f32;
        let adv = fb.measure_ttf_mono("M", px).max(1) as u32;
        let m = Metrics { px, adv, lh: adv * 2 };
        let started = nonos_libc::mk_uptime_ms();
        let (cols, rows) = ((fb.width / m.adv) as usize, (fb.height / m.lh) as usize);
        let fitted = self.scene.as_ref().is_some_and(|s| (s.cols, s.rows) == (cols, rows));
        self.fit(cols, rows);
        if self.cells.is_empty() {
            self.tick(nonos_libc::mk_uptime_ms());
        }
        self.dmg.cell = (m.adv, m.lh);
        let promised =
            self.dmg.promised.take().filter(|_| fitted && (adv, adv * 2) == self.dmg.cell);
        let (x0, y0, x1, y1) = promised.unwrap_or((0, 0, cols, rows));
        let (px0, py0) = (x0 as u32 * m.adv, y0 as u32 * m.lh);
        match promised {
            Some(_) => {
                fb.fill_rect(px0, py0, (x1 - x0) as u32 * m.adv, (y1 - y0) as u32 * m.lh, INK)
            }
            None => fb.fill_rect(0, 0, fb.width, fb.height, INK),
        }
        self.draw_cells(fb, &m, cols, (x0, y0, x1, y1.min(rows)));
        self.guide.paint(fb, font_scale);
        self.guide.paint_card(fb, font_scale);
        self.panel.paint(fb, font_scale);
        self.book.paint(fb, font_scale);
        self.shop.paint(fb, font_scale);
        self.paint_door(fb, m.adv, m.lh, nonos_libc::mk_uptime_ms());
        self.timing.painted(nonos_libc::mk_uptime_ms() - started);
        promised.is_some()
    }
}
