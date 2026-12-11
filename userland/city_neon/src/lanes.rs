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
//! The lines things move along: down the middle of each lane of a block
//! two streets, high over them for the lanes that fly, and along the
//! pavement at the kerb. The place of a mover is a function of the clock alone,
//! so a frame is the same at the same moment.

use alloc::vec::Vec;
use nonos_city::render::building::scramble;
use nonos_city::world::layout::{BLOCK, PLOTS};

use super::chunks::Key;
use super::iso::TILE;

/// A straight run along one axis: its start in units, whether it runs
/// along u (else along v), its length, and which way things go on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lane {
    pub from: (i64, i64),
    pub along_u: bool,
    pub len: i64,
    pub back: bool,
}

impl Lane {
    /// The point `d` units from where a mover enters it.
    pub fn at(&self, d: i64) -> (i64, i64) {
        let d =
            if self.back { self.len - 1 - d.rem_euclid(self.len) } else { d.rem_euclid(self.len) };
        if self.along_u {
            (self.from.0 + d, self.from.1)
        } else {
            (self.from.0, self.from.1 + d)
        }
    }
}

/// Where the `k`th of the movers of a lane is at `now`, going `speed` units a
/// second, `seed` spreading them out.
pub fn place(l: &Lane, k: u32, seed: u32, speed: i64, now: u64) -> i64 {
    (scramble(seed, k, 5) as i64 % l.len) + now as i64 * speed / 1000
}

/// The four lanes of block `b` two streets, offset `side` units either
/// side of the middle of each street.
pub fn lanes(b: Key, side: i64) -> Vec<Lane> {
    let side_len = BLOCK as i64 * TILE;
    let (u0, v0) = (b.0 * side_len, b.1 * side_len);
    let mid = PLOTS as i64 * TILE + TILE / 2;
    let mut out = Vec::with_capacity(4);
    for (off, back) in [(-side, false), (side, true)] {
        out.push(Lane { from: (u0 + mid + off, v0), along_u: false, len: side_len, back });
        out.push(Lane { from: (u0, v0 + mid + off), along_u: true, len: side_len, back });
    }
    out
}

/// The pavement lanes round block `b` plots, just inside the kerb.
pub fn pavements(b: Key) -> Vec<Lane> {
    let side_len = BLOCK as i64 * TILE;
    let (u0, v0) = (b.0 * side_len, b.1 * side_len);
    let edge = PLOTS as i64 * TILE - 2;
    let plots = PLOTS as i64 * TILE;
    alloc::vec![
        Lane { from: (u0 + edge, v0), along_u: false, len: plots, back: false },
        Lane { from: (u0, v0 + edge), along_u: true, len: plots, back: true },
    ]
}
