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
//! AMX: the int8 products of the tile unit. TDPBSSD forms a block exact
//! integer sums for sixteen weight rows against sixteen activations in one
//! instruction; `x86_amx_rows`, `x86_amx_k` and `x86_amx_q6` fold them
//! with the shared scalar steps, so the class gives the bits of every
//! other. Rows one at a time, and Q5_0, run on the AVX2 kernels, which a
//! CPU with AMX also has.
//!
//! The tile instructions are written as assembly: the assembler takes them
//! without the target features of the compiler, and `kernels` hands this table
//! out only once CPUID, XCR0 and the grant of the host (Linux
//! ARCH_REQ_XCOMP_PERM, declared) all say the unit is that of this process.

use super::batch::{ActRow, BatchKind};
use super::{x86_amx_k, x86_amx_q6, x86_amx_rows};
use super::{x86_avx2 as avx2, Kernels};
use core::arch::asm;
use tide_abi::CpuClass;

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

/// Sixteen rows of `kind`, `row_bytes` apart in `w`, against the packed
/// batch; `out` row-major, `acts.len()` per row. `Kernels::rows16` checked
/// the lengths and the kind.
fn rows16(
    kind: BatchKind,
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &mut [f32],
) {
    // SAFETY: reached only through this table, which `kernels` hands out
    // only when the unit and AVX-512 are present and granted.
    unsafe {
        match kind {
            BatchKind::Q8_0 => x86_amx_rows::q8_0(w, row_bytes, acts, packed, out),
            BatchKind::Q4K => x86_amx_k::q4_k(w, row_bytes, acts, packed, out),
            BatchKind::Q6K => x86_amx_q6::q6_k(w, row_bytes, acts, packed, out),
            BatchKind::Q5_0 => {}
        }
    }
}

/// One row at a time the tile unit has nothing to multiply against, so a
/// single row takes VNNI Q8_0 and AVX-512BW K-quants: every AMX machine
/// has both (`amx` checks VNNI first), and they give the same bits.
pub static AMX: Kernels = Kernels {
    class: CpuClass::X86Amx,
    q8_0: super::x86_vnni::q8_0_row,
    q5_0: super::x86_q5::q5_0_row,
    q4_k: super::x86_wide_k::q4_k_row,
    q6_k: super::x86_wide_q6::q6_k_row,
    dot8: avx2::dot8,
    widen: avx2::widen,
    batch: super::x86_avx2_batch::batch,
    tiles: Some(rows16),
};
