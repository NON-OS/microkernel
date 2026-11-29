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
    /// Fit the scene to the window at its font size and draw all of it: the
    /// ink ground, then each cell's pixels and glyph. Always the whole, so
    /// false: never the damage alone (see `damage`).
    pub fn paint(&mut self, fb: &mut PaintBuffer, font_scale: u32) -> bool {
        // The world is an image made of letters: small cells, many of them,
        // each twice as tall as it is wide so the scene's samples are
        // square. Zooming the shell's text zooms the world with it.
        let px = 7.0 + font_scale as f32;
        let adv = fb.measure_ttf_mono("M", px).max(1) as u32;
        let m = Metrics { px, adv, lh: adv * 2 };
        let started = nonos_libc::mk_uptime_ms();
        let (cols, rows) = ((fb.width / m.adv) as usize, (fb.height / m.lh) as usize);
        self.fit(cols, rows);
        // A street not yet shaded is shaded now, but never while the door
        // moves: its end belongs to the terminal's tick, which then draws
        // the shell whole. Ended here, mid-paint, the frame is the street
        // with nothing on it and the shell is never asked for.
        if self.cells.is_empty() && self.door.is_none() {
            self.tick(nonos_libc::mk_uptime_ms());
        }
        self.dmg.cell = (m.adv, m.lh);
        // Ink where the cells do not reach: the margins, or all of it while
        // the street has no cells (the door's frames).
        let (gw, gh) = (cols as u32 * m.adv, rows as u32 * m.lh);
        if self.cells.len() == cols * rows {
            fb.fill_rect(gw, 0, fb.width.saturating_sub(gw), fb.height, INK);
            fb.fill_rect(0, gh, gw, fb.height.saturating_sub(gh), INK);
        } else {
            fb.fill_rect(0, 0, fb.width, fb.height, INK);
        }
        self.draw_cells(fb, &m, cols, (0, 0, cols, rows));
        self.guide.paint(fb, font_scale);
        self.guide.paint_card(fb, font_scale);
        self.panel.paint(fb, font_scale);
        let foot = self.guide.foot(fb, font_scale);
        self.book.paint(fb, font_scale, foot);
        self.shop.paint(fb, font_scale, foot);
        self.rooms.paint(fb, font_scale, foot);
        self.work.board.paint(fb, font_scale, foot);
        self.paint_door(fb, m.adv, m.lh, nonos_libc::mk_uptime_ms());
        self.timing.painted(nonos_libc::mk_uptime_ms() - started);
        false
    }
}
