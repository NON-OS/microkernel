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
//! What stands behind the people: the dusk and the far blocks sliding
//! slower than the street the farther they are, the towers of every file in
//! sight with their windows lit by the records, the catwalk on its struts,
//! the hall approvals board, and the lamps between the districts with
//! the pools of light they throw on the catwalk.

use nonos_city::City;
use nonos_scene::npx::Image;

use super::art::Art;
use super::canvas::{Canvas, Pen, PLAIN};
use super::present::{add, rgb};
use super::street::Street;
use super::view::View;
use super::windows::{light, lit};

/// How far each sky layer slides for a pixel of street, in 256ths: the
/// the depths of terminal, so the two streets move alike.
const DEPTH: [i64; 3] = [0, 38, 90];
/// The lamps' light, and the pool half width and depth on the catwalk.
const GLOW: u32 = 0xFF46_BEE6;
const POOL: (i64, i64) = (30, 7);
/// Where the approvals board stands on the square of the hall.
pub const BOARD: i64 = 112;

/// `img` every `every` pixels along the street from `from`, its top at `y`.
fn tile(c: &mut Canvas, img: &Image, cam: i64, every: i64, from: i64, y: i64) {
    let mut x = (from - cam).rem_euclid(every) - every;
    while x < c.w as i64 {
        c.draw(img, (x, y), PLAIN, |_, _| true);
        x += every;
    }
}

pub fn backdrop(
    c: &mut Canvas,
    art: &Art,
    city: &City,
    street: &Street,
    View { cam, ground }: View,
) {
    let top = art.sky[0].pal.first().copied().map_or(0xFF0A_0814, rgb);
    c.px.fill(top);
    for (img, k) in art.sky.iter().zip(DEPTH) {
        if img.w > 0 {
            tile(c, img, cam * k / 256, img.w as i64, 0, ground + 20 - img.h as i64);
        }
    }
    for p in &street.towers {
        let img = &art.towers[p.kind];
        let x = p.x - cam;
        if x >= c.w as i64 || x + (img.fw() as i64) < 0 {
            continue;
        }
        let l = light(city, p.building);
        c.draw(img, (x, ground + 6 - img.h as i64), PLAIN, |ix, iy| lit(l, p.building, (ix, iy)));
    }
    tile(c, &art.strut, cam, 144, 20, ground + 20);
    tile(c, &art.walk, cam, 48, 0, ground - 10);
    let pending = !city.hall.pending.is_empty();
    let board = Pen { frame: if pending { 1 } else { 0 }, ..PLAIN };
    let fw = art.board.fw() as i64;
    c.draw(&art.board, (BOARD - cam - fw / 2, ground - art.board.h as i64), board, |_, _| true);
}

/// The lamps, lit, and their pools: drawn over the people, as light is.
pub fn lamps(c: &mut Canvas, art: &Art, street: &Street, View { cam, ground }: View) {
    let fw = art.lamp.fw() as i64;
    for (n, &at) in street.lamps.iter().enumerate() {
        let x = at - cam;
        if x + fw < 0 || x - fw > c.w as i64 {
            continue;
        }
        let pen = Pen { frame: 1 + n % 3, ..PLAIN };
        c.draw(&art.lamp, (x - fw / 2, ground - art.lamp.h as i64), pen, |_, _| true);
        for dy in -POOL.1..=POOL.1 {
            for dx in -POOL.0..=POOL.0 {
                let d = dx * dx * 256 / (POOL.0 * POOL.0) + dy * dy * 256 / (POOL.1 * POOL.1);
                let (px, py) = (x + dx, ground - 4 + dy);
                if d < 256 && (0..c.w as i64).contains(&px) && (0..c.h as i64).contains(&py) {
                    let i = py as usize * c.w + px as usize;
                    c.px[i] = add(c.px[i], GLOW, ((256 - d) * 120 / 256) as u32);
                }
            }
        }
    }
}
