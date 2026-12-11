// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

use crate::atlas::Atlas;
use crate::cell::cell;
pub use crate::cell::Memo;
use crate::look::Look;
use crate::math::{floor, v3, V3};
use crate::particles::hash;

pub const CELL_W: f32 = 0.15;
pub const CELL_H: f32 = 0.24;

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
    pub atlas: &'a Atlas,
}

/// One plane `z` deep, `soft` times out of focus, `t` its own clock, with
/// the cell the last pixel fell in.
fn plane(f: &Field<'_>, rd: V3, z: f32, soft: f32, t: f32, memo: &mut Memo) -> V3 {
    if rd.z <= 0.0 {
        return v3(0.0, 0.0, 0.0);
    }
    let p = f.eye + rd * ((z - f.eye.z) / rd.z);
    let col = floor(p.x / CELL_W);
    if memo.key.0 != col as i32 {
        memo.key.0 = col as i32;
        memo.key.1 = i32::MIN;
        memo.speed = 0.10 + 0.30 * hash(col as i32 as u32, 41);
    }
    let v = (p.y + t * memo.speed) / CELL_H;
    let row = floor(v);
    if memo.key.1 != row as i32 {
        *memo = cell(f, col, row, memo.speed, t);
    }
    let (fx, fy) = (p.x / CELL_W - col, v - row);
    let gx = (fx - 0.18) / 0.64 * 8.0;
    let gy = ((1.0 - fy) - 0.12) / 0.76 * 12.0;
    let grid = CELL_H * 0.76 / 12.0;
    let aa = (f.px_angle * (z - f.eye.z) / grid).max(0.05) * soft;
    let d = f.atlas.distance(memo.digit, gx, gy) - 0.55;
    let ink = (0.5 - d / aa).clamp(0.0, 1.0);
    if ink <= 0.0 {
        return v3(0.0, 0.0, 0.0);
    }
    f.look.light * (ink * memo.cyan) + v3(1.0, 1.0, 1.0) * (ink * memo.white)
}

/// The whole field along a ray: a near plane in focus and a far one soft.
/// `memo` holds the last cell of each plane, kept along a row.
pub fn field(f: &Field<'_>, rd: V3, memo: &mut [Memo; 2]) -> V3 {
    let [near, far] = memo;
    plane(f, rd, 2.4, 1.0, f.t, near) + plane(f, rd, 5.5, 3.5, f.t * 0.7, far) * 0.55
}
