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
//! The tile registers: their configuration for one kind of product, one
//! product, and their release.

use core::arch::asm;

/// The tile palette: tmm0..tmm3 four passes' 16 x 16 i32 sums, tmm4 and
/// tmm5 sixteen weight rows of `k` bytes each, tmm6 and tmm7 the
/// activations' `k` values in `k / 4` rows of sixteen four-byte lanes.
#[repr(C, align(64))]
struct Config([u8; 64]);

impl Config {
    fn new(k: usize) -> Config {
        let mut c = Config([0; 64]);
        c.0[0] = 1;
        let (sums, rows, acts) = ((64u16, 16u8), (k as u16, 16), (64, (k / 4) as u8));
        for (t, (cols, rows)) in [sums, sums, sums, sums, rows, rows, acts, acts].iter().enumerate()
        {
            c.0[16 + 2 * t..18 + 2 * t].copy_from_slice(&cols.to_le_bytes());
            c.0[48 + t] = *rows;
        }
        c
    }
}

/// The tile registers configured for `k`-value products, released on drop.
pub(super) struct Tiles;

impl Tiles {
    /// # Safety
    /// The CPU has AMX-TILE and AMX-INT8 and the OS granted this process
    /// the tile state; `kernels` checks both before handing out this class.
    pub(super) unsafe fn begin(k: usize) -> Tiles {
        let c = Config::new(k);
        // SAFETY: the contract of the caller; `c` is the 64 aligned bytes ldtilecfg reads.
        unsafe { asm!("ldtilecfg [{0}]", in(reg) c.0.as_ptr(), options(nostack, readonly)) };
        Tiles
    }

    /// `c[16 m + n]` = the sum over the `k` values of weight row m (at `a`,
    /// rows `stride` bytes apart) times activation n (at `b`, packed).
    ///
    /// # Safety
    /// `a` reads sixteen rows of `k` bytes `stride` apart and `b` reads
    /// `16 k` bytes, all in bounds.
    #[inline(always)]
    pub(super) unsafe fn product(
        &self,
        a: *const u8,
        stride: usize,
        b: *const i8,
        c: &mut [i32; 256],
    ) {
        // SAFETY: the caller contract, and `begin` configured the tiles.
        unsafe {
            asm!(
                "tilezero tmm0",
                "tileloadd tmm4, [{a} + {s}*1]",
                "tileloadd tmm6, [{b} + {w}*1]",
                "tdpbssd tmm0, tmm4, tmm6",
                "tilestored [{c} + {w}*1], tmm0",
                a = in(reg) a, s = in(reg) stride, b = in(reg) b,
                c = in(reg) c.as_mut_ptr(), w = in(reg) 64usize,
                options(nostack),
            )
        };
    }
}

impl Drop for Tiles {
    fn drop(&mut self) {
        // SAFETY: tiles are configured (`begin`), and releasing them is always defined then.
        unsafe { asm!("tilerelease", options(nostack, nomem)) };
    }
}
