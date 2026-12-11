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
//! The split sums of a Q4_K block (`x86_amx_split`) for two groups of sixteen
//! activations at once: four sum tiles, each weight tile loaded once for
//! both groups, so four chains of products run side by side.

use super::x86_amx_tile::Tiles;
use core::arch::asm;

/// Two groups' sum tiles: `c[2 k]` over the hi run and `c[2 k + 1]` over
/// the lo run, for group k.
pub(super) type Pair = [[i32; 256]; 4];

impl Tiles {
    /// `hi_lo` for the groups packed at `b0` and `b1`.
    ///
    /// # Safety
    /// As `hi_lo`, with `b0` and `b1` each reading 4096 bytes.
    #[inline(always)]
    pub(super) unsafe fn hi_lo2(
        &self,
        hi: *const i8,
        lo: *const i8,
        stride: usize,
        b0: *const i8,
        b1: *const i8,
        c: &mut Pair,
    ) {
        // SAFETY: the contract of the caller; each step moves 64 bytes along the
        // rows and 1024 along the packed activations of each group.
        unsafe {
            asm!(
                "tilezero tmm0",
                "tilezero tmm1",
                "tilezero tmm2",
                "tilezero tmm3",
                "mov {n}, 4",
                "2:",
                "tileloadd tmm6, [{b0} + {w}*1]",
                "tileloadd tmm7, [{b1} + {w}*1]",
                "tileloadd tmm4, [{hi} + {s}*1]",
                "tdpbssd tmm0, tmm4, tmm6",
                "tdpbssd tmm2, tmm4, tmm7",
                "tileloadd tmm5, [{lo} + {s}*1]",
                "tdpbssd tmm1, tmm5, tmm6",
                "tdpbssd tmm3, tmm5, tmm7",
                "add {hi}, 64",
                "add {lo}, 64",
                "add {b0}, 1024",
                "add {b1}, 1024",
                "dec {n}",
                "jnz 2b",
                "tilestored [{c} + {w}*1], tmm0",
                "add {c}, 1024",
                "tilestored [{c} + {w}*1], tmm1",
                "add {c}, 1024",
                "tilestored [{c} + {w}*1], tmm2",
                "add {c}, 1024",
                "tilestored [{c} + {w}*1], tmm3",
                hi = inout(reg) hi => _, lo = inout(reg) lo => _, b0 = inout(reg) b0 => _,
                b1 = inout(reg) b1 => _, c = inout(reg) c.as_mut_ptr() => _, n = out(reg) _,
                s = in(reg) stride, w = in(reg) 64usize,
                options(nostack),
            )
        };
    }
}
