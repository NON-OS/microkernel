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
use super::by_act::ByAct;
use super::tiles::TILE_ROWS as TILE;
use super::x86_out::Out;
use super::{x86_amx_k, x86_amx_q6, x86_amx_rows};
use super::{x86_avx2 as avx2, Kernels};
use tide_abi::CpuClass;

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
            BatchKind::Q4K => x86_amx_k::q4_k(w, row_bytes, acts, packed, Out::Rows(out)),
            BatchKind::Q6K => x86_amx_q6::q6_k(w, row_bytes, acts, packed, Out::Rows(out)),
            BatchKind::Q5_0 => {}
        }
    }
}

/// Whole tiles of sixteen rows, one tile at a time through `rows16`.
fn rows(
    kind: BatchKind,
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &mut [f32],
) {
    let tiles = w.chunks(TILE * row_bytes).zip(out.chunks_mut(TILE * acts.len()));
    for (w, out) in tiles {
        rows16(kind, w, row_bytes, acts, packed, out);
    }
}

/// Whole tiles of Q4_K or Q6_K written activation by activation into
/// `out` from weight row `first`, a tile at a time; the rest refused.
/// `Kernels::rows_by_act` checked the lengths, and its caller promised
/// those weight rows of `out` are this call alone.
fn rows_by_act(
    kind: BatchKind,
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &ByAct,
    first: usize,
) -> bool {
    for (t, w) in w.chunks(TILE * row_bytes).enumerate() {
        let to = Out::Acts(out, first + TILE * t);
        // SAFETY: reached only through this table, which `kernels` hands
        // out only when the unit and AVX-512 are present and granted.
        unsafe {
            match kind {
                BatchKind::Q4K => x86_amx_k::q4_k(w, row_bytes, acts, packed, to),
                BatchKind::Q6K => x86_amx_q6::q6_k(w, row_bytes, acts, packed, to),
                _ => return false,
            }
        }
    }
    true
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
    gate: super::x86_gate::gate,
    batch: super::x86_avx2_batch::batch,
    tiles: Some(rows),
    by_act: Some(rows_by_act),
};
