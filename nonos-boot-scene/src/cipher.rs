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

//! The cipher field behind the mark: columns of hex on two planes, the
//! bytes the loader is really checking (the kernel measurement and its
//! signatures). Each column falls at its own pace with a bright head. Until
//! the decode front reaches a column its characters churn; behind the front
//! they settle into the true bytes, and the front itself flares as it
//! passes. The front moves with the checks the loader completes.

use crate::glyphs::distance;
use crate::look::Look;
use crate::math::{exp, floor, v3, V3};
use crate::particles::hash;

const CELL_W: f32 = 0.15;
const CELL_H: f32 = 0.24;

/// What the field is drawn from at a moment.
pub struct Field<'a> {
    pub look: &'a Look,
    pub eye: V3,
    pub t: f32,
    /// How far the decode front has crossed, 0 to 1.
    pub reveal: f32,
    /// The bytes the columns settle into.
    pub data: &'a [u8],
    /// The angle one pixel spans.
    pub px_angle: f32,
}

/// One plane `z` deep, `soft` times out of focus, `t` its own clock.
fn plane(f: &Field<'_>, rd: V3, z: f32, soft: f32, t: f32) -> V3 {
    let (look, eye, reveal, data, px_world) = (f.look, f.eye, f.reveal, f.data, f.px_angle);
    if rd.z <= 0.0 {
        return v3(0.0, 0.0, 0.0);
    }
    let tz = (z - eye.z) / rd.z;
    let p = eye + rd * tz;
    let col = floor(p.x / CELL_W);
    let ci = col as i32 as u32;
    let speed = 0.10 + 0.30 * hash(ci, 41);
    let v = (p.y + t * speed) / CELL_H;
    let row = floor(v);
    let ri = row as i32 as u32;
    let (fx, fy) = (p.x / CELL_W - col, v - row);
    let gx = (fx - 0.18) / 0.64 * 8.0;
    let gy = ((1.0 - fy) - 0.12) / 0.76 * 12.0;
    let front = -4.0 + 8.0 * reveal;
    let settled = p.x < front;
    let digit = if settled && !data.is_empty() {
        let k = (ri.wrapping_mul(7).wrapping_add(ci.wrapping_mul(13))) as usize % (data.len() * 2);
        (data[k / 2] >> (4 * (1 - k % 2) as u8)) & 15
    } else {
        (hash(ci ^ ri.wrapping_mul(977), floor(t * 14.0 + hash(ci, 3) * 9.0) as i32 as u32) * 16.0)
            as u8
    };
    let grid = CELL_H * 0.76 / 12.0;
    let aa = (px_world * tz / grid).max(0.05) * soft;
    let d = distance(digit, gx, gy) - 0.55;
    let ink = ((0.5 - d / aa).clamp(0.0, 1.0))
        * (gx > -1.0 && gx < 9.0 && gy > -1.0 && gy < 13.0) as u32 as f32;
    /* The head runs down its column; rows above it trail its light. */
    let wrap = |x: f32| x - 34.0 * floor(x / 34.0);
    let behind = wrap(row + t * speed * 6.0 / CELL_H + hash(ci, 5) * 60.0);
    let trail = exp(-behind * 0.22);
    let flare = exp(-((p.x - front) / 0.18) * ((p.x - front) / 0.18));
    let fade = exp(-(p.x * p.x * 0.05 + p.y * p.y * 0.12));
    let level = if settled { 0.030 + 0.040 * trail } else { 0.010 + 0.060 * trail };
    look.light * (ink * fade * (level + 0.35 * flare))
        + v3(1.0, 1.0, 1.0) * (ink * fade * flare * 0.12)
}

/// The whole field along a ray: a near plane in focus and a far one soft.
pub fn field(f: &Field<'_>, rd: V3) -> V3 {
    plane(f, rd, 2.4, 1.0, f.t) + plane(f, rd, 5.5, 3.5, f.t * 0.7) * 0.55
}
