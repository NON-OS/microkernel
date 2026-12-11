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
//! Cutting a view-space polygon at the near plane: what lies behind the eye
//! cannot be projected, so a face the camera stands inside, a wall beside
//! the avatar, a road under it, is cut where it crosses NEAR and only the
//! part ahead is drawn. Each corner carries its surface coordinates along.

use alloc::vec::Vec;

use super::camera::NEAR;
use super::trig::V3;

/// A corner in view space with its surface coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Corner {
    pub p: V3,
    pub u: i64,
    pub v: i64,
}

fn cut(a: Corner, b: Corner) -> Corner {
    let (za, zb) = (a.p.z - NEAR, b.p.z - NEAR);
    let span = za - zb;
    let at = |x: i64, y: i64| x + (y - x) * za / span;
    Corner {
        p: V3 { x: at(a.p.x, b.p.x), y: at(a.p.y, b.p.y), z: NEAR },
        u: at(a.u, b.u),
        v: at(a.v, b.v),
    }
}

/// The part of `poly` at or beyond the near plane, as a polygon; empty when
/// none of it is.
pub fn clip_near(poly: &[Corner]) -> Vec<Corner> {
    let mut out = Vec::with_capacity(poly.len() + 2);
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (ain, bin) = (a.p.z >= NEAR, b.p.z >= NEAR);
        if ain {
            out.push(a);
        }
        if ain != bin {
            out.push(cut(a, b));
        }
    }
    out
}
