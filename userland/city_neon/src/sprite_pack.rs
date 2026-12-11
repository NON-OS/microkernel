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
//! A kept tower held small: only the pixels it drew, row by row, each its
//! albedo, its depth as an offset from the tower nearest, its kind and
//! height; its light only where it gives any; and each flicker with where
//! it falls and the base it changes, so moving a flicker needs no lookup.
//! A sprite whose depths span more than an i16 is not packed: laid empty,
//! the tower is drawn straight in (tower_kept.rs checks `fits`).

use alloc::vec::Vec;

use super::gbuf::{Gbuf, Texel};

/// A pixel the sprite drew: where in its box, and what.
pub struct Px {
    pub at: (i64, i64),
    pub depth: i32,
    pub kind: u8,
    pub lift: i16,
    pub texel: Texel,
}

/// A pixel a flicker tick draws differently: where in the box, the tick,
/// the base it replaces and what it draws instead.
pub struct Flick {
    pub at: (u16, u16),
    pub tick: u8,
    pub base: Texel,
    pub texel: Texel,
    i: u32,
}

pub struct Sprite {
    /// Where the corner of the box falls from the foot pixel of the tower, its size.
    pub d: (i64, i64),
    pub w: usize,
    pub h: usize,
    /// Runs of drawn pixels: row, first column, length.
    spans: Vec<(u16, u16, u16)>,
    albedo: Vec<u32>,
    near: i32,
    depth: Vec<i16>,
    kind: Vec<u8>,
    lift: Vec<i16>,
    /// The pixels that give light, by their place in the runs.
    emit: Vec<(u32, u32)>,
    pub flicker: Vec<Flick>,
    pub fits: bool,
}

impl Sprite {
    /// `g` drawn pixels, its corner at `d`, with the flickers `flicker`
    /// (index in `g`, tick, texel), in index order within each tick.
    pub fn pack(g: &Gbuf, d: (i64, i64), flicker: Vec<(usize, u8, Texel)>) -> Sprite {
        let drawn = |i: usize| g.depth[i] != i32::MIN;
        let near = (0..g.depth.len()).filter(|&i| drawn(i)).map(|i| g.depth[i]).min().unwrap_or(0);
        let far = (0..g.depth.len()).filter(|&i| drawn(i)).map(|i| g.depth[i]).max().unwrap_or(0);
        let fits = far - near <= i16::MAX as i32 && g.w <= u16::MAX as usize && g.h <= u16::MAX as usize;
        let mut s = Sprite { d, w: g.w, h: g.h, spans: Vec::new(), albedo: Vec::new(), near, depth: Vec::new(),
            kind: Vec::new(), lift: Vec::new(), emit: Vec::new(), flicker: Vec::new(), fits };
        if !fits {
            return s;
        }
        let mut packed = alloc::vec![u32::MAX; g.w * g.h];
        for y in 0..g.h {
            let mut x = 0;
            while x < g.w {
                if !drawn(y * g.w + x) {
                    x += 1;
                    continue;
                }
                let x0 = x;
                while x < g.w && drawn(y * g.w + x) {
                    let i = y * g.w + x;
                    packed[i] = s.albedo.len() as u32;
                    if g.emit[i] != 0 {
                        s.emit.push((s.albedo.len() as u32, g.emit[i]));
                    }
                    s.albedo.push(g.albedo[i]);
                    s.depth.push((g.depth[i] - near) as i16);
                    s.kind.push(g.kind[i]);
                    s.lift.push(g.lift[i]);
                    x += 1;
                }
                s.spans.push((y as u16, x0 as u16, (x - x0) as u16));
            }
        }
        for (i, tick, texel) in flicker {
            let base = Texel { albedo: g.albedo[i], emit: g.emit[i] };
            let at = ((i % g.w) as u16, (i / g.w) as u16);
            s.flicker.push(Flick { at, tick, base, texel, i: packed[i] });
        }
        s
    }

    /// The bytes the sprite holds.
    pub fn bytes(&self) -> usize {
        self.albedo.len() * 9 + self.emit.len() * 8 + self.spans.len() * 6 + self.flicker.len() * 24
    }

    /// Every pixel the sprite drew, in order, as it is at tick `t`.
    pub fn each(&self, t: u8, mut f: impl FnMut(Px)) {
        let mut emit = self.emit.iter().peekable();
        let mut patch = self.flicker.iter().filter(|p| p.tick == t).peekable();
        let mut i = 0u32;
        for &(y, x0, len) in &self.spans {
            for x in x0..x0 + len {
                let k = i as usize;
                let mut texel = Texel { albedo: self.albedo[k], emit: 0 };
                if emit.peek().is_some_and(|e| e.0 == i) {
                    texel.emit = emit.next().map_or(0, |e| e.1);
                }
                if patch.peek().is_some_and(|p| p.i == i) {
                    texel = patch.next().map_or(texel, |p| p.texel);
                }
                let depth = self.near + self.depth[k] as i32;
                f(Px { at: (x as i64, y as i64), depth, kind: self.kind[k], lift: self.lift[k], texel });
                i += 1;
            }
        }
    }
}
