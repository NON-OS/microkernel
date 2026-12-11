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
//! size, a builder under a hard hat with a pack, a planner in a long coat,
//! a trim on the body in the colour of what it is doing, legs that stride
//! as it walks, arms up and a hop as it celebrates, and over its head a
//! plate with its number. Farther back it is a small figure, then a point.
//! Behind a wall it shows through as a silhouette of its colour.

use super::crowd::{Doing, Person};
use super::gbuf::{kind, Gbuf, Texel};
use super::glyphs::digit;
use super::iso::{depth, View};
use super::palette::*;

const BUILDER: [&[u8; 7]; 14] = [
    b".ll.ll.", b"..l.l..", b"..l.l..", b"..l.l..", b"..l.l..", b"..bbb..", b".tbbbt.", b".bbbbbp",
    b".bbbbbp", b".tbbbt.", b"..sss..", b"..sss..", b".hhhhh.", b"..hhh..",
];
const PLANNER: [&[u8; 7]; 14] = [
    b".ll.ll.", b"..l.l..", b"..l.l..", b".cl.lc.", b"ccccccc", b".tccct.", b".ccccc.", b".ccccc.",
    b".ccccc.", b".tccct.", b"..sss..", b"..sss..", b".dsssd.", b"..ddd..",
];
const STRIDE: [&[u8; 7]; 4] = [b"l.....l", b".l...l.", b"..l.l..", b"..l.l.."];

/// The colour of what a person is doing.
pub fn trim(d: Doing) -> u32 {
    match d {
        Doing::Walking | Doing::Working => MAGENTA,
        Doing::Celebrating => CYAN,
        Doing::Blocked => RED,
        Doing::Waiting => AMBER,
    }
}

fn paint(c: u8, t: u32) -> Option<Texel> {
    let plain = |a| Some(Texel { albedo: a, emit: 0 });
    match c {
        b't' => Some(Texel { albedo: t, emit: ramp(t).core }),
        b'h' => plain(mix(LAMP, INK, 80)),
        b's' => plain(mix(LAMP, MIST, 70)),
        b'b' | b'p' => plain(mix(MIST, INK, 70)),
        b'c' => plain(mix(STEEL, MIST, 200)),
        b'd' => plain(DUSK),
        b'l' => plain(STEEL),
        _ => None,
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
            for (dy, c) in [(0, b'l'), (1, b'b'), (2, b't'), (3, b's')] {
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
    plate(g, (x, y - 17 - hop), d, p.id, t, ghost);
}

/// The number plate whose bottom middle is (x, y).
fn plate(g: &mut Gbuf, (x, y): (i64, i64), d: i32, id: u16, t: u32, ghost: u32) {
    let digits: alloc::vec::Vec<u8> = alloc::format!("{id}").bytes().map(|b| b - b'0').collect();
    let w = digits.len() as i64 * 4 + 1;
    let x0 = x - w / 2;
    for py in -1..6 {
        for px in 0..w {
            let k = px - 1;
            let on = k >= 0
                && digit(digits.get((k / 4) as usize).copied().unwrap_or(0), k % 4, 4 - py.min(4));
            let lit = (0..5).contains(&py) && k % 4 < 3 && on;
            let tx = if lit {
                Texel { albedo: t, emit: ramp(t).hot }
            } else {
                Texel { albedo: VOID, emit: scale(ramp(t).spill, 60) }
            };
            g.put_or_ghost((x0 + px, y - py), d, kind::LEFT, 18, tx, if lit { ghost } else { 0 });
        }
    }
}
