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
//! Boxes, which the city is built of: a footprint on the ground and a
//! height, drawn as the three faces the eye sees, its top and its two
//! fronts. Every pixel of a face asks the face shader what it is, given
//! where on the face it lies, so walls and roofs are textured in code.

use super::gbuf::{kind, Gbuf, Texel};
use super::iso::{depth, View};

/// A box from (u0, v0) to (u1, v1) on the ground, from z0 up to z1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block {
    pub u0: i64,
    pub v0: i64,
    pub u1: i64,
    pub v1: i64,
    pub z0: i64,
    pub z1: i64,
}

/// Which face a pixel is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    /// The roof: across is u from u0, along is v from v0.
    Top,
    /// The front facing down-left (v = v1): across is u from u0.
    Left,
    /// The front facing down-right (u = u1): across from the corner at v1.
    Right,
}

/// The pixel of What a face is, at `across` along the face and `up` above the
/// box foot (on the roof, `up` is the second axis).
pub type Shader<'a> = &'a mut dyn FnMut(Face, i64, i64) -> Texel;

pub fn block(g: &mut Gbuf, view: &View, b: Block, shade: Shader) {
    let lift = |z: i64| z.clamp(0, i16::MAX as i64) as i16;
    let step = view.step() as usize;
    for u in (b.u0..b.u1).step_by(step) {
        for z in (b.z0..b.z1).step_by(step) {
            let t = shade(Face::Left, u - b.u0, z - b.z0);
            g.put(view.at(u, b.v1, z), depth(u, b.v1), kind::LEFT, lift(z), t);
        }
    }
    for v in (b.v0..b.v1).step_by(step) {
        for z in (b.z0..b.z1).step_by(step) {
            let t = shade(Face::Right, b.v1 - 1 - v, z - b.z0);
            let (x, y) = view.at(b.u1, v, z);
            g.put((x - 1, y), depth(b.u1, v), kind::RIGHT, lift(z), t);
        }
    }
    flat(g, view, b, kind::TOP, &mut |a, c| shade(Face::Top, a, c));
}

/// A flat of kind `k` at the top of the box, every unit of its footprint.
pub fn flat(g: &mut Gbuf, view: &View, b: Block, k: u8, shade: &mut dyn FnMut(i64, i64) -> Texel) {
    let step = view.step() as usize;
    for u in (b.u0..b.u1).step_by(step) {
        for v in (b.v0..b.v1).step_by(step) {
            let t = shade(u - b.u0, v - b.v0);
            g.put(view.at(u, v, b.z1), depth(u, v), k, b.z1.clamp(0, 999) as i16, t);
        }
    }
}
