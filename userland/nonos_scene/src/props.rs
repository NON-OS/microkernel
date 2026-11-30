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

//! The places' things, each moving only for a cause: the console's monitor
//! steps a face for each surge of messages, the signboard's lights run as
//! fast as the processors are busy (the hotel and the jobs board are in
//! `work`), the almanac's and the market's banners
//! scroll while the player is near, and the keeper breathes and turns to
//! face the player.

use crate::canvas::{Canvas, Pen, PLAIN};
use crate::npx::Image;
use crate::spot::{place, Spot};
use crate::street::KEEPER;
use crate::Renderer;

/// How near the player must be for a banner to scroll, in pixels.
const NOTICE: f32 = 64.0;
/// Seconds the keeper takes to breathe in, and out.
const BREATH: f32 = 1.1;

/// `img` centred on street x `at`, its top `up` pixels above the ground.
pub fn put(c: &mut Canvas, img: &Image, at: f32, up: i64, pen: Pen, cam: i64, ground: i64) {
    let x = at as i64 - cam - img.fw() as i64 / 2;
    c.draw(img, (x, ground - up), pen, |_, _| true);
}

impl Renderer {
    pub(crate) fn draw_props(&mut self, cam: i64, g: i64) {
        let (a, c, t, hx) = (&self.art, &mut self.canvas, self.t, self.hero.x);
        let pen = |frame: usize| Pen { frame, ..PLAIN };
        let near = |s: Spot| (place(s) - hx).abs() < NOTICE;
        let roll = |s: Spot, n: usize| if near(s) { (t * 6.0) as usize % n } else { 0 };
        let console = place(Spot::Console);
        put(c, &a.antenna, console - 30.0, a.antenna.h as i64, PLAIN, cam, g);
        put(c, &a.boxes[2], console, a.boxes[2].h as i64, PLAIN, cam, g);
        put(c, &a.monitor, console, 48, pen(self.face % 4), cam, g);
        put(c, &a.neon, place(Spot::Sign), 98, pen(self.neon as usize % 4), cam, g);
        let book = place(Spot::Book);
        put(c, &a.boxes[1], book, a.boxes[1].h as i64, PLAIN, cam, g);
        put(c, &a.scroll, book, 74, pen(roll(Spot::Book, 4)), cam, g);
        let stall = place(Spot::Stall);
        for dx in [-16.0, 16.0] {
            put(c, &a.boxes[0], stall + dx, a.boxes[0].h as i64, PLAIN, cam, g);
        }
        // On the canopy, over the head of whoever stands at the stall.
        put(c, &a.market, stall, 73, pen(roll(Spot::Stall, 3)), cam, g);
        // The keeper is drawn facing west: it turns when the player is east.
        let turn = Pen { frame: (t / BREATH) as usize % 2, flip: hx > KEEPER, bright: 256 };
        put(c, &a.vendor, KEEPER, a.vendor.h as i64, turn, cam, g);
    }
}
