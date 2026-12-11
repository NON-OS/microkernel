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
//! Finding a face surface coordinates along a row. Where its depth hardly
//! changes across it, as for anything far away or seen square on, they run
//! straight across the screen and are stepped in 16.16 fixed point with a
//! divide a row. Otherwise they are worked out exactly every RUN pixels and
//! stepped straight between, a divide a run rather than a pixel.

use super::raster::Projected;

/// Pixels between exact coordinates on a face seen in depth.
pub const RUN: i64 = 16;

/// A run of a row: the coordinates where it starts, their step a pixel,
/// both in 16.16, and how many pixels it holds.
#[derive(Debug, Clone, Copy, Default)]
pub struct Run {
    pub u: i64,
    pub v: i64,
    pub du: i64,
    pub dv: i64,
    pub len: i64,
}

pub struct Coords {
    v: [Projected; 3],
    area: i64,
    /// The coordinates of each corner, when the face is flat to the eye.
    flat: Option<([i64; 3], [i64; 3])>,
}

fn dot(e: &[i64; 3], k: [i64; 3]) -> i128 {
    (0..3).map(|i| e[i] as i128 * k[i] as i128).sum()
}

impl Coords {
    pub fn new(v: [Projected; 3], area: i64) -> Coords {
        let iz = v.map(|p| p.iz.max(1));
        let (lo, hi) =
            (iz.iter().min().copied().unwrap_or(1), iz.iter().max().copied().unwrap_or(1));
        let flat = ((hi - lo) * 32 < lo).then(|| {
            (core::array::from_fn(|i| v[i].uz / iz[i]), core::array::from_fn(|i| v[i].vz / iz[i]))
        });
        Coords { v, area, flat }
    }

    /// The run starting where the edge functions are `e`, which step by
    /// `step` a pixel, with `left` pixels of the row to go.
    pub fn run(&self, e: &[i64; 3], step: &[i64; 3], left: i64) -> Run {
        if let Some((u, v)) = self.flat {
            let a = self.area as i128;
            let at = |k: [i64; 3]| ((dot(e, k) << 16) / a) as i64;
            let by = |k: [i64; 3]| ((dot(step, k) << 16) / a) as i64;
            return Run { u: at(u), v: at(v), du: by(u), dv: by(v), len: left };
        }
        let n = RUN.min(left).max(1);
        let ahead = [e[0] + step[0] * n, e[1] + step[1] * n, e[2] + step[2] * n];
        let (a, b) = (self.exact(e), self.exact(&ahead));
        Run { u: a.0, v: a.1, du: (b.0 - a.0) / n, dv: (b.1 - a.1) / n, len: n }
    }

    /// The coordinates in 16.16 where the edge functions are `e`: each
    /// corner u/z and v/z weighed by them, over 1/z weighed the same.
    fn exact(&self, e: &[i64; 3]) -> (i64, i64) {
        let iz = dot(e, self.v.map(|p| p.iz));
        if iz <= 0 {
            return (0, 0);
        }
        let at = |k: [i64; 3]| ((dot(e, k) << 16) / iz) as i64;
        (at(self.v.map(|p| p.uz)), at(self.v.map(|p| p.vz)))
    }
}
