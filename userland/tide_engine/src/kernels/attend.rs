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
//! The one attention head of one row over its decoded keys and values: scores
//! by the class `dot8`, scaled; softmax by tide `exp::exp`; each value
//! weighed into the output in key order, each term one fused multiply-add
//! (`fused::fma`). A class with AVX2 runs the same
//! arithmetic eight keys and 64 outputs at a time (`x86_attend`), each
//! score and each output made by the same operations in the same order,
//! so every class gives the same bits.

use super::Kernels;
use alloc::vec::Vec;
#[cfg(target_arch = "x86_64")]
use tide_abi::CpuClass;

/// `o` (zeros on entry) gets the head: `q` (already rounded through f16)
/// against the `hd`-value keys `ks` and the `o.len()`-value values `vs`.
pub fn head(k: &Kernels, q: &[f32], ks: &[f32], vs: &[f32], scale: f32, o: &mut [f32]) {
    let hd = q.len();
    let n = ks.len() / hd.max(1);
    let mut s = Vec::with_capacity(n);
    #[cfg(target_arch = "x86_64")]
    if avx2(k) {
        s.resize(n, 0.0);
        // SAFETY: these classes' tables are handed out only once CPUID shows
        // AVX2, which the two functions need.
        unsafe { super::x86_attend::scores(q, ks, scale, &mut s) };
        weights(k, &mut s);
        // SAFETY: weigh needs AVX2 too, which these classes' tables are
        // handed out only with.
        unsafe { super::x86_attend::weigh(&s, vs, o) };
        return;
    }
    s.extend(ks.chunks_exact(hd).map(|key| k.dot8(q, key) * scale));
    weights(k, &mut s);
    for (p, v) in s.iter().zip(vs.chunks_exact(o.len())) {
        for (acc, x) in o.iter_mut().zip(v) {
            *acc = super::fused::fma(*p, *x, *acc);
        }
    }
}

/// `heads` for queries `qs` (`hd` values each) of one cache head: query i
/// meets keys and values below `upto[i]` of `ks` and `vs`, into `o`
/// i-th `o.len() / upto.len()` values (zeros on entry). Each query bits
/// are `head` for it alone.
pub fn heads(
    k: &Kernels,
    qs: &[f32],
    ks: &[f32],
    vs: &[f32],
    upto: &[usize],
    scale: f32,
    o: &mut [f32],
) {
    let m = upto.len();
    let (hd, hv) = (qs.len() / m.max(1), o.len() / m.max(1));
    #[cfg(target_arch = "x86_64")]
    if avx2(k) {
        let n = upto.iter().copied().max().unwrap_or(0);
        let mut s = alloc::vec![0f32; m * n];
        // SAFETY: these classes' tables are handed out only once CPUID shows
        // AVX2, which the two functions need.
        unsafe { super::x86_attend_many::scores(qs, ks, upto, scale, n, &mut s, wide(k)) };
        for (i, u) in upto.iter().enumerate() {
            weights(k, &mut s[i * n..i * n + u]);
        }
        // SAFETY: weigh needs AVX2 too, which these classes' tables are
        // handed out only with.
        unsafe { super::x86_attend_many::weigh(&s, vs, upto, n, o, wide(k)) };
        return;
    }
    for (i, u) in upto.iter().enumerate() {
        let q = &qs[i * hd..(i + 1) * hd];
        head(k, q, &ks[..u * hd], &vs[..u * hv], scale, &mut o[i * hv..(i + 1) * hv]);
    }
}

/// Scores to softmax weights: each `exp(s - max)` (tide `exp::exp`)
/// over their sum, as `s * (1 / sum)`, the sum taken in key order.
fn weights(k: &Kernels, s: &mut [f32]) {
    let max = s.iter().fold(f32::NEG_INFINITY, |m, v| m.max(*v));
    s.iter_mut().for_each(|v| *v -= max);
    super::exp::exp_slice(k, s);
    let inv = 1.0 / s.iter().fold(0f32, |sum, v| sum + v);
    s.iter_mut().for_each(|v| *v *= inv);
}

/// Whether `k` is a class with AVX2.
#[cfg(target_arch = "x86_64")]
fn avx2(k: &Kernels) -> bool {
    matches!(k.class, CpuClass::X86V3 | CpuClass::X86Avx512 | CpuClass::X86Vnni | CpuClass::X86Amx)
}

/// Whether `k` is a class with AVX-512 (`x86_attend_two`).
#[cfg(target_arch = "x86_64")]
fn wide(k: &Kernels) -> bool {
    matches!(k.class, CpuClass::X86Avx512 | CpuClass::X86Vnni | CpuClass::X86Amx)
}
