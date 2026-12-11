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
//! A person drawn (art bible, sections 6 and 7): 14 pixels tall at full
//! size, a builder or a planner (`figures`) with trims in the colour of
//! what it is doing, legs that stride as it walks, arms up and a hop as it
//! celebrates, and over its head a plate with its role and number
//! (`plate`). Farther back it is a small figure, then a point. Behind a
//! wall it shows through as a silhouette of its colour.

use super::crowd::{Doing, Person};
use super::figures::{paint, BUILDER, PLANNER, STRIDE};
use super::gbuf::{kind, Gbuf, Texel};
use super::iso::{depth, View};
use super::palette::*;
use super::plate::plate;

/// The colour of what a person is doing.
pub fn trim(d: Doing) -> u32 {
    match d {
        Doing::Walking | Doing::Working => MAGENTA,
        Doing::Celebrating => CYAN,
        Doing::Blocked => RED,
        Doing::Waiting => AMBER,
    }
}

pub fn draw(g: &mut Gbuf, view: &View, p: &Person) {
    let (x, y) = view.at(p.at.0, p.at.1, 0);
    let (d, t) = (depth(p.at.0, p.at.1) + 1, trim(p.doing));
    let glow = Texel { albedo: t, emit: ramp(t).hot };
    let ghost = scale(ramp(t).core, 170);
    match view.out {
        0 => {}
        1 => {
            for (dy, c) in [(0, b'L'), (1, b'B'), (2, b't'), (3, b's')] {
                let tx = if c == b't' { glow } else { paint(c, t).unwrap_or(glow) };
                g.put_or_ghost((x, y - dy), d, kind::LEFT, dy as i16, tx, ghost);
            }
            return;
        }
        _ => return g.put_or_ghost((x, y), d, kind::LEFT, 1, glow, ghost),
    }
    let rows = if p.planner { PLANNER } else { BUILDER };
    let striding = p.doing == Doing::Walking && (p.steps / 2) % 2 == 1;
    let cheering = p.doing == Doing::Celebrating;
    let hop = (cheering && (p.steps + p.id as i64) % 2 == 0) as i64;
    for (dy, row) in rows.iter().enumerate() {
        let row = if striding && dy < 4 { STRIDE[dy] } else { row };
        for (dx, &c) in row.iter().enumerate() {
            if let Some(tx) = paint(c, t) {
                g.put_or_ghost(
                    (x + dx as i64 - 3, y - dy as i64 - hop),
                    d,
                    kind::LEFT,
                    dy as i16,
                    tx,
                    ghost,
                );
            }
        }
    }
    if cheering {
        for (dx, dy) in [(-3, 11), (3, 11), (-3, 12), (3, 12)] {
            g.put((x + dx, y - dy - hop), d, kind::LEFT, dy as i16, glow);
        }
    }
    plate(g, (x, y - 17 - hop), (p.id, p.planner), t);
}
