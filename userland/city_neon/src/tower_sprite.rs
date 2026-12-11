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
//! One finished tower drawn once, all seven ways its windows can flicker: a
//! the flicker of failing tube follows the quarter of the clock seconds modulo 7
//! (rooms.rs), so the tower is drawn at each of the seven, the box its
//! pixels fill kept as a base, and every pixel one of the seven draws
//! differently kept with the value of that draw. Laying the sprite for a tick
//! lays the base with that tick pixels over it: the tower drawn at that
//! tick, pixel for pixel.

use alloc::vec::Vec;

use super::building::{Spec, FLOOR, MOST};
use super::gbuf::{Gbuf, Texel};
use super::iso::View;

/// Room round the footprint of a tower in its scratch picture, for its crown.
const MARGIN: i64 = 64;
/// The ticks a flicker repeats in.
pub const TICKS: u32 = 7;

pub struct Sprite {
    /// The pixels of the tower at tick 0, the box they fill, from `d` off its
    /// foot pixel.
    pub d: (i64, i64),
    pub g: Gbuf,
    /// The pixels a tick draws differently: (index in `g`, tick, texel).
    pub flicker: Vec<(u32, u8, Texel)>,
}

/// Tower `s` with its foot at frame pixel `foot` of `view`, drawn into a
/// picture of its own at tick `t`, and where the corner of that picture falls.
fn draw(view: &View, s: &Spec, foot: (i64, i64), (cu, cv): (i64, i64), t: u32) -> (Gbuf, (i64, i64)) {
    let half = (s.half + 2) * 2 / view.step() + MARGIN;
    let tall = ((MOST * FLOOR + 40) >> view.out) + MARGIN;
    let mut g = Gbuf::new((2 * half) as usize, (tall + half) as usize);
    let d = (-half, -tall);
    let at = View { ox: view.ox - foot.0 - d.0, oy: view.oy - foot.1 - d.1, out: view.out };
    let mut s = *s;
    s.state.tick = t;
    super::tower::tower(&mut g, &at, &s, (cu, cv), 0);
    (g, d)
}

/// The box of `g` drawn pixels: first and last column and row, if any.
fn bounds(g: &Gbuf) -> Option<(usize, usize, usize, usize)> {
    let drawn = |x: usize, y: usize| g.depth[y * g.w + x] != i32::MIN;
    let rows: Vec<usize> = (0..g.h).filter(|&y| (0..g.w).any(|x| drawn(x, y))).collect();
    let (&y0, &y1) = (rows.first()?, rows.last()?);
    let x0 = (0..g.w).find(|&x| rows.iter().any(|&y| drawn(x, y)))?;
    let x1 = (0..g.w).rev().find(|&x| rows.iter().any(|&y| drawn(x, y)))?;
    Some((x0, x1, y0, y1))
}

/// `g` cut to the box `b`.
fn cut(g: &Gbuf, (x0, x1, y0, y1): (usize, usize, usize, usize)) -> Gbuf {
    let mut out = Gbuf::new(x1 - x0 + 1, y1 - y0 + 1);
    for y in y0..=y1 {
        let (from, to) = (y * g.w + x0..y * g.w + x1 + 1, (y - y0) * out.w..(y - y0 + 1) * out.w);
        out.albedo[to.clone()].copy_from_slice(&g.albedo[from.clone()]);
        out.emit[to.clone()].copy_from_slice(&g.emit[from.clone()]);
        out.depth[to.clone()].copy_from_slice(&g.depth[from.clone()]);
        out.kind[to.clone()].copy_from_slice(&g.kind[from.clone()]);
        out.lift[to].copy_from_slice(&g.lift[from]);
    }
    out
}

impl Sprite {
    /// Tower `s`, its foot at frame pixel `foot`, drawn at each tick of the
    /// flicker. A flicker changes the light of a window, never where anything
    /// stands, so the seven draws fill one box with the same depths.
    pub fn new(view: &View, s: &Spec, foot: (i64, i64), at: (i64, i64)) -> Sprite {
        let (first, d) = draw(view, s, foot, at, 0);
        let Some(b) = bounds(&first) else {
            return Sprite { d, g: Gbuf::new(0, 0), flicker: Vec::new() };
        };
        let g = cut(&first, b);
        let mut flicker = Vec::new();
        for t in 1..TICKS {
            let other = cut(&draw(view, s, foot, at, t).0, b);
            for i in 0..g.albedo.len() {
                if other.albedo[i] != g.albedo[i] || other.emit[i] != g.emit[i] {
                    flicker.push((i as u32, t as u8, Texel { albedo: other.albedo[i], emit: other.emit[i] }));
                }
            }
        }
        Sprite { d: (d.0 + b.0 as i64, d.1 + b.2 as i64), g, flicker }
    }

    /// The bytes the sprite holds: 15 a pixel of its box, 12 a flicker.
    pub fn bytes(&self) -> usize {
        self.g.albedo.len() * 15 + self.flicker.len() * 12
    }

    /// Lay the sprite into `frame` at tick `tick`, its foot at `foot`, each
    /// pixel through `put`, as the tower drawn straight in writes it.
    pub fn lay(&self, frame: &mut Gbuf, foot: (i64, i64), tick: u32) {
        let t = (tick % TICKS) as u8;
        let mut patch = self.flicker.iter().filter(|f| f.1 == t).peekable();
        for i in 0..self.g.albedo.len() {
            if self.g.depth[i] == i32::MIN {
                continue;
            }
            let mut tx = Texel { albedo: self.g.albedo[i], emit: self.g.emit[i] };
            if patch.peek().is_some_and(|f| f.0 == i as u32) {
                tx = patch.next().map_or(tx, |f| f.2);
            }
            let (x, y) = ((i % self.g.w) as i64, (i / self.g.w) as i64);
            let at = (foot.0 + self.d.0 + x, foot.1 + self.d.1 + y);
            frame.put(at, self.g.depth[i], self.g.kind[i], self.g.lift[i], tx);
        }
    }
}
