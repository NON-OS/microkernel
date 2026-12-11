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
//! Four tile products in one pass, each into its own sum tile. Storing a
//! product sums and reading them straight back waits on the store; four
//! products issued before their stores keep the unit busy while the first
//! sums land, and the caller reads them only after the last store.

use super::x86_amx_tile::Tiles;
use core::arch::asm;

/// The sums of four consecutive passes: `c[p][16 m + n]`.
pub(super) type Four = [[i32; 256]; 4];

impl Tiles {
    /// `c[p]` = `product` of weight rows at `a + p a_step` and packed
    /// activations at `b + p b_step`, rows `stride` bytes apart, for p in
    /// 0..4.
    ///
    /// # Safety
    /// For each p, `a + p a_step` reads sixteen rows of `k` bytes `stride`
    /// apart and `b + p b_step` reads `16 k` bytes, all in bounds.
    #[inline(always)]
    pub(super) unsafe fn four(
        &self,
        a: *const u8,
        a_step: usize,
        stride: usize,
        b: *const i8,
        b_step: usize,
        c: &mut Four,
    ) {
        // SAFETY: the contract of the caller, `begin` configured the tiles, and
        // `c` is four runs of 1024 writable bytes, one after the other.
        unsafe {
            asm!(
                "tilezero tmm0",
                "tilezero tmm1",
                "tilezero tmm2",
                "tilezero tmm3",
                "tileloadd tmm4, [{a} + {s}*1]",
                "tileloadd tmm6, [{b} + {w}*1]",
                "tdpbssd tmm0, tmm4, tmm6",
                "add {a}, {da}",
                "add {b}, {db}",
                "tileloadd tmm5, [{a} + {s}*1]",
                "tileloadd tmm7, [{b} + {w}*1]",
                "tdpbssd tmm1, tmm5, tmm7",
                "add {a}, {da}",
                "add {b}, {db}",
                "tileloadd tmm4, [{a} + {s}*1]",
                "tileloadd tmm6, [{b} + {w}*1]",
                "tdpbssd tmm2, tmm4, tmm6",
                "add {a}, {da}",
                "add {b}, {db}",
                "tileloadd tmm5, [{a} + {s}*1]",
                "tileloadd tmm7, [{b} + {w}*1]",
                "tdpbssd tmm3, tmm5, tmm7",
                "tilestored [{c} + {w}*1], tmm0",
                "add {c}, 1024",
                "tilestored [{c} + {w}*1], tmm1",
                "add {c}, 1024",
                "tilestored [{c} + {w}*1], tmm2",
                "add {c}, 1024",
                "tilestored [{c} + {w}*1], tmm3",
                a = inout(reg) a => _, b = inout(reg) b => _,
                c = inout(reg) c.as_mut_ptr() => _,
                s = in(reg) stride, w = in(reg) 64usize, da = in(reg) a_step, db = in(reg) b_step,
                options(nostack),
            )
        };
    }
}
