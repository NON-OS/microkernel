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
//! Walking the city: the street nearest a point, the corners of a walk
//! from one door to another along the streets, and a point along it.

use nonos_city::world::layout::{BLOCK, PLOTS};

use super::iso::TILE;

/// The middle of the street nearest `w` along one axis.
pub fn road(w: i64) -> i64 {
    let b = BLOCK as i64 * TILE;
    let k = (w - PLOTS as i64 * TILE - TILE / 2).div_euclid(b);
    let line = |k: i64| k * b + PLOTS as i64 * TILE + TILE / 2;
    if w - line(k) <= line(k + 1) - w {
        line(k)
    } else {
        line(k + 1)
    }
}

/// The corners of the walk from `a` to `b` along the streets.
pub fn route(a: (i64, i64), b: (i64, i64)) -> [(i64, i64); 5] {
    let (rv, ru) = (road(a.1), road(b.0));
    [a, (a.0, rv), (ru, rv), (ru, b.1), b]
}

/// The point `d` units along `path`.
pub fn along(path: &[(i64, i64); 5], mut d: i64) -> (i64, i64) {
    for w in path.windows(2) {
        let l = (w[1].0 - w[0].0).abs() + (w[1].1 - w[0].1).abs();
        if d <= l && l > 0 {
            return (w[0].0 + (w[1].0 - w[0].0) * d / l, w[0].1 + (w[1].1 - w[0].1) * d / l);
        }
        d -= l;
    }
    path[4]
}
