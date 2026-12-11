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
//! SME: the int8 outer products of the streaming matrix unit. SMOPA adds, into
//! each of a ZA tile 32-bit elements, four products of a weight row
//! four values with an activation four, so with the vectors cut to 64
//! bytes one instruction serves sixteen rows and sixteen activations, as
//! The tile of AMX does. The sums go to memory by tile row, and `arm_sme_rows`
//! and `arm_sme_k` fold them with the shared steps, so the class gives
//! the bits of every other. Rows one at a time, and Q5_0, run on the dot-product
//! kernels, which every CPU with SME also has.
//!
//! Streaming mode forbids the NEON code the compiler may emit, so a whole
//! run of products is one assembly block between SMSTART and SMSTOP. Linux
//! saves the streaming state; the host declares the class from its hwcaps.

use super::batch::{ActRow, BatchKind};
use super::tiles::TILE_ROWS;
use core::arch::asm;

/// The streaming vector length in bytes.
///
/// # Safety
/// The CPU has SME; `class_arm::available` asks only once the host declared it.
pub(super) unsafe fn svl() -> usize {
    let bytes: usize;
    // SAFETY: the contract of the caller; RDSVL reads a length and nothing else.
    unsafe {
        asm!(".arch_extension sme", "rdsvl {0}, #1", out(reg) bytes, options(nomem, nostack))
    };
    bytes
}

/// The vector bytes a pass uses: sixteen lanes of four bytes. A longer
/// streaming vector runs with its tail predicated off.
pub(super) const PASS_BYTES: usize = 4 * TILE_ROWS;

/// For each of `chunks` chunks of `quads` four-value steps, the 16 x 16
/// sums of weight rows (`wq`, step-major: each step sixteen rows' four
/// bytes) against activations (`acts`, `tiles::pack` layout), written to
/// `c` as 256 i32 per chunk, row-major by weight row.
///
/// # Safety
/// SME with its int8 products is granted, the streaming vector is at
/// least `PASS_BYTES`, `chunks` and `quads` are at least 1, `wq` and `acts`
/// read `64 chunks quads` bytes, and `c` writes `256 chunks` i32.
pub(super) unsafe fn sums(
    wq: *const i8,
    acts: *const i8,
    chunks: usize,
    quads: usize,
    c: *mut i32,
) {
    // SAFETY: the contract of the caller. SMSTART and SMSTOP clear every vector
    // and predicate register, so all are declared clobbered, the
    // callee-saved d8 to d15 among them.
    unsafe {
        asm!(
            ".arch_extension sme",
            "smstart",
            "ptrue p0.b, vl64",
            "ptrue p1.s, vl16",
            "1:",
            "zero {{za}}",
            "mov {q}, {quads}",
            "2:",
            "ld1b {{z0.b}}, p0/z, [{w}]",
            "ld1b {{z1.b}}, p0/z, [{a}]",
            "smopa za0.s, p0/m, p0/m, z0.b, z1.b",
            "add {w}, {w}, #64",
            "add {a}, {a}, #64",
            "subs {q}, {q}, #1",
            "b.ne 2b",
            "mov w12, #0",
            "3:",
            "st1w {{za0h.s[w12, 0]}}, p1, [{c}]",
            "add {c}, {c}, #64",
            "add w12, w12, #1",
            "cmp w12, #16",
            "b.lt 3b",
            "subs {n}, {n}, #1",
            "b.ne 1b",
            "smstop",
            w = inout(reg) wq => _, a = inout(reg) acts => _, c = inout(reg) c => _,
            n = inout(reg) chunks => _, quads = in(reg) quads, q = out(reg) _,
            out("w12") _, out("p0") _, out("p1") _, out("ffr") _,
            out("v0") _, out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v5") _,
            out("v6") _, out("v7") _, out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _, out("v16") _, out("v17") _,
            out("v18") _, out("v19") _, out("v20") _, out("v21") _, out("v22") _, out("v23") _,
            out("v24") _, out("v25") _, out("v26") _, out("v27") _, out("v28") _, out("v29") _,
            out("v30") _, out("v31") _,
            options(nostack),
        )
    };
}

/// Sixteen rows of `kind` against the packed batch; `Kernels::rows16`
/// checked the lengths and the kind.
pub(super) fn rows16(
    kind: BatchKind,
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &mut [f32],
) {
    use super::{arm_sme_k, arm_sme_rows};
    match kind {
        BatchKind::Q8_0 => arm_sme_rows::q8_0(w, row_bytes, acts, packed, out),
        BatchKind::Q4K => arm_sme_k::q4_k(w, row_bytes, acts, packed, out),
        BatchKind::Q6K => arm_sme_k::q6_k(w, row_bytes, acts, packed, out),
        BatchKind::Q5_0 => {}
    }
}
