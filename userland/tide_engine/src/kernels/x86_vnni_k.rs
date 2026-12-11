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
//! The VNNI table sixteen rows against a packed batch: Q4_K by
//! `x86_vnni_k4`, Q6_K by `x86_vnni_q6`, each folding as the AMX kernels
//! do, Q8_0 by `q8`, so each output has the bits of every other class.

use super::batch::{ActRow, BatchKind};
use super::by_act::ByAct;
use super::x86_out::Out;
#[path = "x86_vnni_q8.rs"]
mod q8;

/// The VNNI table whole tiles of sixteen rows: `Kernels::rows` checked
/// the lengths. Q4_K and Q6_K take every tile against each pair of
/// activation groups while the pair is in cache.
pub(super) fn rows(
    kind: BatchKind,
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &mut [f32],
) {
    match kind {
        // SAFETY: reached only through the VNNI table, which `kernels`
        // hands out once CPUID shows AVX-512 VNNI, BW and VL.
        BatchKind::Q4K => unsafe {
            super::x86_vnni_k4::q4_k(w, row_bytes, acts, packed, Out::Rows(out))
        },
        // SAFETY: as Q4_K: the VNNI table alone reaches this.
        BatchKind::Q6K => unsafe {
            super::x86_vnni_q6::q6_k(w, row_bytes, acts, packed, Out::Rows(out))
        },
        // SAFETY: as Q4_K: the VNNI table alone reaches this.
        BatchKind::Q8_0 => unsafe { q8::q8_0(w, row_bytes, acts, packed, Out::Rows(out)) },
        _ => {
            let rows = w.chunks_exact(row_bytes).zip(out.chunks_exact_mut(acts.len().max(1)));
            for (row, o) in rows {
                super::x86_avx2_batch::batch(&super::x86_vnni::VNNI, kind, row, acts, o);
            }
        }
    }
}

/// The whole tiles of the VNNI table written activation by activation into
/// `out` from weight row `first`: Q4_K and Q6_K, the rest refused.
/// `Kernels::rows_by_act` checked the lengths, and its caller promised
/// those weight rows of `out` are this call alone.
pub(super) fn rows_by_act(
    kind: BatchKind,
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &ByAct,
    first: usize,
) -> bool {
    let to = Out::Acts(out, first);
    match kind {
        // SAFETY: reached only through the VNNI table, which `kernels`
        // hands out once CPUID shows AVX-512 VNNI, BW and VL.
        BatchKind::Q4K => unsafe { super::x86_vnni_k4::q4_k(w, row_bytes, acts, packed, to) },
        // SAFETY: as Q4_K: the VNNI table alone reaches this.
        BatchKind::Q6K => unsafe { super::x86_vnni_q6::q6_k(w, row_bytes, acts, packed, to) },
        _ => return false,
    }
    true
}
