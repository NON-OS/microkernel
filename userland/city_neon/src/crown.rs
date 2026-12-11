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
//! The crown of a tower, which shapes the skyline: a spire tapering to a needle
//! with its beacon, a billboard on posts at the back of the roof lit with
//! the name of the building, an overhang (a top tier wider than the one under
//! it, made in the tiers), or a flat roof carrying its gear.

use super::building::Spec;
use super::gbuf::{kind, Gbuf, Texel};
use super::glyphs::{on, H, W};
use super::iso::{depth, View};
use super::palette::*;
use super::prism::{block, Block, Face};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Crown {
    Flat,
    Spire,
    Billboard,
    Overhang,
}

fn metal(f: Face) -> Texel {
    Texel {
        albedo: if f == Face::Top { mix(STEEL, MIST, 90) } else { mix(SLATE, STEEL, 120) },
        emit: 0,
    }
}

/// A spire on a top of side `w` with its corner at (u, v), `z` up; its
/// the beacon of needle in `c`.
pub fn spire(g: &mut Gbuf, view: &View, (u, v, z): (i64, i64, i64), w: i64, c: u32) {
    let (mut z, mid) = (z, (u + w / 2, v + w / 2));
    for k in [6, 4, 2] {
        let h = (w * k / 20).max(1);
        let b =
            Block { u0: mid.0 - h, v0: mid.1 - h, u1: mid.0 + h, v1: mid.1 + h, z0: z, z1: z + 10 };
        block(g, view, b, &mut |f, _, up| match up {
            9 if f != Face::Top => Texel { albedo: c, emit: ramp(c).core },
            _ => metal(f),
        });
        z += 10;
    }
    let needle = Block { u0: mid.0, v0: mid.1, u1: mid.0 + 1, v1: mid.1 + 1, z0: z, z1: z + 24 };
    block(g, view, needle, &mut |f, _, _| metal(f));
    let tip = Texel { albedo: c, emit: ramp(c).hot };
    g.put(view.at(mid.0, mid.1, z + 24), depth(mid.0, mid.1) + 1, kind::TOP, (z + 24) as i16, tip);
}

/// A billboard on a top of side `w` with its corner at (u, v), `z` up,
/// showing `name`, the building, in `c`.
pub fn billboard(
    g: &mut Gbuf,
    view: &View,
    (u, v, z): (i64, i64, i64),
    w: i64,
    name: &[u8],
    c: u32,
) {
    let (lift, high) = (4, H + 4);
    for pu in [u + 1, u + w - 2] {
        let post = Block { u0: pu, v0: v + 1, u1: pu + 1, v1: v + 2, z0: z, z1: z + lift };
        block(g, view, post, &mut |f, _, _| metal(f));
    }
    let panel = Block { u0: u, v0: v + 1, u1: u + w, v1: v + 2, z0: z + lift, z1: z + lift + high };
    let span = name.len() as i64 * (W + 1);
    let from = (w - span) / 2;
    block(g, view, panel, &mut |f, a, up| {
        if f != Face::Left {
            return metal(f);
        }
        let (x, y) = (a - from, high - 3 - up);
        let letter = (x >= 0 && x < span).then(|| name[(x / (W + 1)) as usize]);
        let lit = letter.is_some_and(|l| on(l, x % (W + 1), y));
        match (lit, up == 0 || up == high - 1) {
            (true, _) => Texel { albedo: c, emit: ramp(c).hot },
            (false, true) => Texel { albedo: c, emit: ramp(c).core },
            _ => Texel { albedo: VOID, emit: ramp(c).spill },
        }
    });
}

/// The beacon colour of a spire on `s`: its state, or the mist of the night.
pub fn beacon(s: &Spec) -> u32 {
    match (s.state.failing, s.state.busy, s.state.lit >= s.floors) {
        (true, _, _) => RED,
        (_, true, _) => MAGENTA,
        (_, _, true) => CYAN,
        _ => MIST,
    }
}
