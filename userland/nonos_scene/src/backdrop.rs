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

//! What stands still: the dusk and the far blocks behind, sliding slower
//! than the street the farther they are, the towers with their windows lit
//! by the machine's pace, and the catwalk on its struts. Drawn into its own
//! canvas, again only when the camera or a window changes.

use crate::canvas::{Canvas, PLAIN};
use crate::npx::Image;
use crate::windows::{lit, shown};
use crate::{Renderer, WINDOWS};

/// How far each sky layer slides for a pixel of street, in 256ths.
const DEPTH: [i64; 3] = [0, 38, 90];

impl Renderer {
    pub(crate) fn backdrop(&mut self, cam: i64, ground: i64) {
        let key = (cam, shown(&self.level[..WINDOWS]));
        if self.back_key == Some(key) {
            return;
        }
        self.back_key = Some(key);
        let back = &mut self.back;
        let art = &self.art;
        // Above the dusk, if the window is that tall, its top colour.
        let top = art.sky[0].pal.first().copied().unwrap_or([10, 8, 20]);
        back.px.fill(top);
        for (img, k) in art.sky.iter().zip(DEPTH) {
            let w = img.w as i64;
            if w == 0 {
                continue;
            }
            let mut x = -(cam * k / 256).rem_euclid(w);
            while x < back.w as i64 {
                back.draw(img, (x, ground + 20 - img.h as i64), PLAIN, |_, _| true);
                x += w;
            }
        }
        let (rooms, level) = (&art.rooms, &self.level[..WINDOWS]);
        let y = ground + 6 - art.towers.h as i64;
        back.draw(&art.towers, (-cam, y), PLAIN, |x, y| lit(rooms.at(0, x, y), level));
        tile(back, &art.strut, cam, 144, 20, ground + 20);
        tile(back, &art.walk, cam, 48, 0, ground - 10);
    }
}

/// `img` every `every` pixels along the street from `from`, its top at `y`.
fn tile(back: &mut Canvas, img: &Image, cam: i64, every: i64, from: i64, y: i64) {
    let mut x = (from - cam).rem_euclid(every) - every;
    while x < back.w as i64 {
        back.draw(img, (x, y), PLAIN, |_, _| true);
        x += every;
    }
}
