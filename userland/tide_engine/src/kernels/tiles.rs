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
//! A batch laid out for tile products. A tile unit multiplies sixteen
//! weight rows by sixteen activations at once, taking the activations
//! four values per lane: for every sixteen activations and every four
//! values v, the sixteen activations' four bytes side by side. Packed once
//! per matmul, the tile loads of every task read it as it lies.

use super::batch::{ActRow, BatchKind};
use alloc::vec;
use alloc::vec::Vec;

/// The rows one tile pass takes, and the activations it meets at once.
pub const TILE_ROWS: usize = 16;

/// The kinds tile products serve: those whose values fit a signed byte as
/// they are or once unpacked. Q5_0 stays with the row kernels; its rows
/// are few (an output head at most) and its unpacking costs what it saves.
pub fn tiled(kind: BatchKind) -> bool {
    matches!(kind, BatchKind::Q8_0 | BatchKind::Q4K | BatchKind::Q6K)
}

/// The batch from which tile products beat the batched row kernels, as
/// measured on the 4-vCPU Xeon (tide_engine/README.md, M2): Q8_0 tiles load
/// straight from the weights, while the K-quants first unpack sixteen rows,
/// which only a fuller tile repays.
pub fn tile_from(kind: BatchKind) -> usize {
    match kind {
        BatchKind::Q8_0 => 4,
        _ => 16,
    }
}

/// The values in a row of `row_bytes` of `kind`; None unless the row is
/// whole blocks. The tile kernels take the length of a row from its bytes, so a
/// batch is tiled only when every activation has this many values.
pub fn row_values(kind: BatchKind, row_bytes: usize) -> Option<usize> {
    let (values, bytes) = match kind {
        BatchKind::Q8_0 => (32, 34),
        BatchKind::Q5_0 => (32, 22),
        BatchKind::Q4K => (256, 144),
        BatchKind::Q6K => (256, 210),
    };
    row_bytes.is_multiple_of(bytes).then_some(row_bytes / bytes * values)
}

/// The bytes `pack` makes for `acts` rows of `len` values.
pub fn packed_len(acts: usize, len: usize) -> usize {
    acts.div_ceil(TILE_ROWS) * TILE_ROWS * len
}

/// The bytes `pack` adds after the values for K-quant activations (those
/// with block sums): four quads of sixteen i32 per group and block.
pub fn quads_len(acts: &[ActRow], len: usize) -> usize {
    match acts.first() {
        Some(a) if !a.bsums.is_empty() => acts.len().div_ceil(TILE_ROWS) * (len / 256) * QUADS,
        _ => 0,
    }
}

/// Bytes of one group and the quads of the block.
const QUADS: usize = 4 * TILE_ROWS * 4;

/// Group `g` quads for block `b`, from a batch of `acts` packed at `len`.
#[cfg(target_arch = "x86_64")]
pub(super) fn quads(packed: &[i8], acts: usize, len: usize, g: usize, b: usize) -> &[i8] {
    let at = packed_len(acts, len) + (g * (len / 256) + b) * QUADS;
    &packed[at..at + QUADS]
}

/// `acts` in tile order: group g of sixteen activations, then value v / 4,
/// then activation n of the group, then v % 4. A group missing
/// activations are zeros, whose products nobody reads. K-quant activations
/// are followed by each group and the quads of the block: quad the lane of the q n holds
/// activation n sums of 16-value groups 4 q and 4 q + 1 added, as an i16,
/// and of groups 4 q + 2 and 4 q + 3 above it, for the minimums' fold.
pub fn pack(acts: &[ActRow], len: usize) -> Vec<i8> {
    let mut out = vec![0i8; packed_len(acts.len(), len) + quads_len(acts, len)];
    if quads_len(acts, len) > 0 {
        for (g, group) in acts.chunks(TILE_ROWS).enumerate() {
            for b in 0..len / 256 {
                let at = packed_len(acts.len(), len) + (g * (len / 256) + b) * QUADS;
                for (n, a) in group.iter().enumerate() {
                    let s = |j: usize| {
                        a.bsums[16 * b + 2 * j] as i32 + a.bsums[16 * b + 2 * j + 1] as i32
                    };
                    for q in 0..4 {
                        let v = (s(2 * q) & 0xffff) | (s(2 * q + 1) << 16);
                        let lane = at + 4 * (TILE_ROWS * q + n);
                        out[lane..lane + 4].copy_from_slice(&v.to_le_bytes().map(|x| x as i8));
                    }
                }
            }
        }
    }
    for (g, group) in acts.chunks(TILE_ROWS).enumerate() {
        let base = &mut out[g * TILE_ROWS * len..(g + 1) * TILE_ROWS * len];
        for (n, a) in group.iter().enumerate() {
            for (q, four) in a.qs[..len].chunks_exact(4).enumerate() {
                let at = q * 4 * TILE_ROWS + 4 * n;
                base[at..at + 4].copy_from_slice(four);
            }
        }
    }
    out
}
