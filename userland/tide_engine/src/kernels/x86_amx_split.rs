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
//! The scaled sums of a Q4_K block whole in the tile unit. Each sub-block
//! 6-bit scale is 8 hi + lo with hi and lo in 0..=7, so a value times hi,
//! and times lo, is at most 105 and still a signed byte. Weights unpacked
//! once so are two runs of bytes, and the sums of a block are 8 times the hi
//! run products plus those of the lo run, exactly, in i32: sixteen rows against
//! sixteen activations in two sum tiles, 64 values a product.

use super::tiles::TILE_ROWS as T;
use super::x86_amx_tile::Tiles;
use crate::quant::q4_k;
use alloc::vec;
use alloc::vec::Vec;
use core::arch::asm;

/// The two sum tiles of a block: `c[0]` over the hi run, `c[1]` over the lo.
pub(super) type HiLo = [[i32; 256]; 2];

/// Sixteen Q4_K rows' values times their sub-blocks' hi and lo scales,
/// 256 bytes a block each, row-major: row m, block b at 256 (blocks m + b).
pub(super) fn split(w: &[u8], row_bytes: usize) -> (Vec<i8>, Vec<i8>) {
    let blocks = row_bytes / q4_k::BLOCK;
    let (mut hi, mut lo) = (vec![0i8; T * 256 * blocks], vec![0i8; T * 256 * blocks]);
    for m in 0..T {
        for b in 0..blocks {
            let blk = &w[m * row_bytes + q4_k::BLOCK * b..][..q4_k::BLOCK];
            let (sc, _) = q4_k::scales_mins(&blk[4..16]);
            let at = m * 256 * blocks + 256 * b;
            for (j, v) in q4_k::unpack(blk).iter().enumerate() {
                let s = sc[j / 32];
                hi[at + j] = (v * (s >> 3)) as i8;
                lo[at + j] = (v * (s & 7)) as i8;
            }
        }
    }
    (hi, lo)
}

impl Tiles {
    /// `c[0]` and `c[1]` = the sums over 256 values of the hi and lo runs'
    /// sixteen rows (at `hi` and `lo`, rows `stride` bytes apart) times the
    /// activations (at `b`, packed), four products of 64 values each.
    ///
    /// # Safety
    /// The tiles are configured for 64-value products (`begin(64)`); `hi`
    /// and `lo` read sixteen rows of 256 bytes `stride` apart and `b` reads
    /// 4096 bytes, all in bounds.
    #[inline(always)]
    pub(super) unsafe fn hi_lo(
        &self,
        hi: *const i8,
        lo: *const i8,
        stride: usize,
        b: *const i8,
        c: &mut HiLo,
    ) {
        // SAFETY: the contract of the caller; each step moves 64 bytes along the
        // rows and 1024 along the packed activations, four steps in all.
        unsafe {
            asm!(
                "tilezero tmm0",
                "tilezero tmm1",
                "mov {n}, 4",
                "2:",
                "tileloadd tmm6, [{b} + {w}*1]",
                "tileloadd tmm4, [{hi} + {s}*1]",
                "tdpbssd tmm0, tmm4, tmm6",
                "tileloadd tmm5, [{lo} + {s}*1]",
                "tdpbssd tmm1, tmm5, tmm6",
                "add {hi}, 64",
                "add {lo}, 64",
                "add {b}, 1024",
                "dec {n}",
                "jnz 2b",
                "tilestored [{c} + {w}*1], tmm0",
                "add {c}, 1024",
                "tilestored [{c} + {w}*1], tmm1",
                hi = inout(reg) hi => _, lo = inout(reg) lo => _, b = inout(reg) b => _,
                c = inout(reg) c.as_mut_ptr() => _, n = out(reg) _,
                s = in(reg) stride, w = in(reg) 64usize,
                options(nostack),
            )
        };
    }
}
