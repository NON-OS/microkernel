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

//! The figure on the street, driven and drawn.

use crate::hero::STEP;
use crate::Renderer;

impl Renderer {
    /// Walk the figure for `dt` seconds toward screen direction (sx, sy),
    /// x right and y up, each -1 to 1; (0, 0) to stand. The street runs
    /// east and west, so only x moves it. True when the frame changed.
    pub fn walk(&mut self, sx: f32, _sy: f32, dt: f32) -> bool {
        let was = (self.hero.moving, self.hero.left);
        let changed = self.hero.walk(sx, dt);
        self.kick(was);
        changed
    }

    /// Where the figure stands: x along the street in pixels, and 0, the
    /// street having no depth.
    pub fn figure_at(&self) -> (f32, f32) {
        (self.hero.x, 0.0)
    }

    /// Where a click at window column `col` sends the figure: the place in
    /// reach of the street there, if one is, and its x; else the street's
    /// x there, kept to where the figure can stand.
    pub fn pointed(&self, col: usize) -> (f32, Option<crate::Spot>) {
        let x = crate::street::camera(self.hero.x, self.cols) as f32 + col as f32;
        match crate::spot::near(x) {
            Some(s) => (crate::spot::place(s), Some(s)),
            None => (x.clamp(crate::hero::EDGE, crate::street::CITY - crate::hero::EDGE), None),
        }
    }

    pub(crate) fn draw_hero(&mut self, cam: i64, ground: i64) {
        let h = &self.hero;
        let (img, frame) = if h.moving {
            (&self.art.run, (h.stride / STEP) as usize % 8)
        } else {
            (&self.art.idle, (self.t * 5.0) as usize % 4)
        };
        let pen = crate::canvas::Pen { frame, flip: h.left, bright: 256 };
        let x = h.x as i64 - cam - img.fw() as i64 / 2;
        // The frames' soles are on their last row.
        self.canvas.draw(img, (x, ground - img.h as i64 + 1), pen, |_, _| true);
    }
}
