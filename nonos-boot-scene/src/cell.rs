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

//! One character cell of the cipher field: its digit, settled or churning,
//! and how bright it glows, worked out once per cell.

use crate::cipher::{Field, CELL_H, CELL_W};
use crate::math::{exp, floor};
use crate::particles::hash;

/// What one character cell shows, worked out once and kept while the
/// pixels of a row stay in the cell.
#[derive(Clone, Copy)]
pub struct Memo {
    pub key: (i32, i32),
    pub speed: f32,
    pub digit: u8,
    /// The cyan and the white the cell glows with at full ink.
    pub cyan: f32,
    pub white: f32,
}

impl Memo {
    pub const EMPTY: Memo =
        Memo { key: (i32::MIN, i32::MIN), speed: 0.0, digit: 0, cyan: 0.0, white: 0.0 };
}

/// The cell at column `col`, row `row` of a plane, at clock `t`.
pub fn cell(f: &Field<'_>, col: f32, row: f32, speed: f32, t: f32) -> Memo {
    let (ci, ri) = (col as i32 as u32, row as i32 as u32);
    /* The centre of the cell decides: settled or not, flare and fade. */
    let (cx, cy) = ((col + 0.5) * CELL_W, (row + 0.5) * CELL_H - t * speed);
    /* The front crosses both planes edge to edge, the far plane being the
    wider: from 6.5 left of centre to 6.5 right, past every column. */
    let front = -6.5 + 13.0 * f.reveal;
    let settled = cx < front;
    let digit = if settled && !f.data.is_empty() {
        let k =
            (ri.wrapping_mul(7).wrapping_add(ci.wrapping_mul(13))) as usize % (f.data.len() * 2);
        (f.data[k / 2] >> (4 * (1 - k % 2) as u8)) & 15
    } else {
        (hash(ci ^ ri.wrapping_mul(977), floor(t * 14.0 + hash(ci, 3) * 9.0) as i32 as u32) * 16.0)
            as u8
    };
    /* The head runs down its column; rows above it trail its light. */
    let wrap = |x: f32| x - 34.0 * floor(x / 34.0);
    let behind = wrap(row + t * speed * 6.0 / CELL_H + hash(ci, 5) * 60.0);
    let trail = exp(-behind * 0.22);
    let k = (cx - front) / 0.18;
    let flare = if k.abs() < 3.0 { exp(-k * k) } else { 0.0 };
    let fade = exp(-(cx * cx * 0.05 + cy * cy * 0.12));
    let level = if settled { 0.030 + 0.040 * trail } else { 0.010 + 0.060 * trail };
    Memo {
        key: (ci as i32, ri as i32),
        speed,
        digit,
        cyan: fade * (level + 0.35 * flare),
        white: fade * flare * 0.12,
    }
}
