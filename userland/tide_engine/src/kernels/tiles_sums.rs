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
//! What a packed K-quant batch carries after its values: for each group of
//! sixteen activations and each block, the activations' sums of their
//! 16-value groups, laid out for the tile kernels' folds, so that each is
//! made once a batch rather than once per sixteen weight rows.
//! - Quads (Q4_K minimums): quad the lane of the q n holds activation n sums of
//!   groups 4 q and 4 q + 1 added, as an i16, and of groups 4 q + 2 and
//!   4 q + 3 above it.
//! - Pairs (Q6_K offset): the lane of pair p n holds activation the sum of n of
//!   group 2 p as an i16 and of group 2 p + 1 above it.

use super::batch::ActRow;
#[cfg(target_arch = "x86_64")]
use super::tiles::packed_len;
use super::tiles::TILE_ROWS;

/// Bytes of one group and the quads of the block, and of its pairs.
const QUADS: usize = 4 * TILE_ROWS * 4;
const PAIRS: usize = 8 * TILE_ROWS * 4;

/// The bytes after the values for activations with block sums; 0 without.
pub fn sums_len(acts: &[ActRow], len: usize) -> usize {
    match acts.first() {
        Some(a) if !a.bsums.is_empty() => {
            acts.len().div_ceil(TILE_ROWS) * (len / 256) * (QUADS + PAIRS)
        }
        _ => 0,
    }
}

/// Group `g` sums for block `b`, from a batch of `acts` packed at `len`.
#[cfg(target_arch = "x86_64")]
fn sums(packed: &[i8], acts: usize, len: usize, g: usize, b: usize) -> &[i8] {
    let at = packed_len(acts, len) + (g * (len / 256) + b) * (QUADS + PAIRS);
    &packed[at..at + QUADS + PAIRS]
}

/// Group `g` quads for block `b`: four registers' worth.
#[cfg(target_arch = "x86_64")]
pub(super) fn quads(packed: &[i8], acts: usize, len: usize, g: usize, b: usize) -> &[i8] {
    &sums(packed, acts, len, g, b)[..QUADS]
}

/// Group `g` pairs for block `b`: eight registers' worth.
#[cfg(target_arch = "x86_64")]
pub(super) fn pairs(packed: &[i8], acts: usize, len: usize, g: usize, b: usize) -> &[i8] {
    &sums(packed, acts, len, g, b)[QUADS..]
}

/// Writes every group and block sums into `out` (`sums_len` bytes).
pub(super) fn write(out: &mut [i8], acts: &[ActRow], len: usize) {
    if sums_len(acts, len) == 0 {
        return;
    }
    let mut lane =
        |at: usize, v: i32| out[at..at + 4].copy_from_slice(&v.to_le_bytes().map(|x| x as i8));
    for (g, group) in acts.chunks(TILE_ROWS).enumerate() {
        for b in 0..len / 256 {
            let at = (g * (len / 256) + b) * (QUADS + PAIRS);
            for (n, a) in group.iter().enumerate() {
                let sums = &a.bsums[16 * b..16 * b + 16];
                let s = |j: usize| sums[2 * j] as i32 + sums[2 * j + 1] as i32;
                for q in 0..4 {
                    lane(at + 4 * (TILE_ROWS * q + n), (s(2 * q) & 0xffff) | (s(2 * q + 1) << 16));
                }
                for p in 0..8 {
                    let v = (sums[2 * p] as i32 & 0xffff) | ((sums[2 * p + 1] as i32) << 16);
                    lane(at + QUADS + 4 * (TILE_ROWS * p + n), v);
                }
            }
        }
    }
}
