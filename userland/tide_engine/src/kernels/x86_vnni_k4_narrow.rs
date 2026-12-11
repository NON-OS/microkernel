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
//! `x86_vnni_k4_sums::sums` by 256-bit vpdpbusd, for CPUs that run a
//! 512-bit instruction as two 256-bit halves (`declared::narrow`): a
//! the sixteen activations of the group are two registers of eight, two rows meet
//! two groups at once, and each sub-block sums are scaled as there. The
//! integers are the same, so the bits are.

use super::tiles::TILE_ROWS as T;
use super::x86_amx_kfold::Facts;
use core::arch::x86_64::*;

/// Rows formed at once.
const R: usize = 2;
type Run<'a> = &'a [[u8; 4]; 64];
type Packed<'a> = &'a [[i8; 64]; 64];

/// 32 readable bytes from the start of `a`.
#[target_feature(enable = "avx2")]
fn load32(a: &[i8]) -> __m256i {
    let a = &a[..32];
    // SAFETY: `a` is 32 readable bytes, as the load reads, and the load has
    // no alignment rule.
    unsafe { _mm256_loadu_si256(a.as_ptr().cast()) }
}

/// Two rows' scaled sums against `G` groups: `[group][row][half]`.
#[target_feature(enable = "avx512f,avx512vl,avx512vnni,avx2")]
fn two<const G: usize>(q: [Run; R], sc: [[u8; 8]; R], b: [Packed; G]) -> [[[__m256i; 2]; R]; G] {
    let mut acc = [[[_mm256_setzero_si256(); 2]; R]; G];
    let scales: [[u8; R]; 8] = core::array::from_fn(|s| core::array::from_fn(|r| sc[r][s]));
    for (s, ks) in scales.iter().enumerate() {
        let mut sub = [[[_mm256_setzero_si256(); 2]; R]; G];
        for step in 8 * s..8 * s + 8 {
            let a: [[__m256i; 2]; G] =
                core::array::from_fn(|g| [load32(&b[g][step][..32]), load32(&b[g][step][32..])]);
            for r in 0..R {
                let w = _mm256_set1_epi32(i32::from_le_bytes(q[r][step]));
                for g in 0..G {
                    for h in 0..2 {
                        sub[g][r][h] = _mm256_dpbusd_epi32(sub[g][r][h], w, a[g][h]);
                    }
                }
            }
        }
        for (r, k) in ks.iter().enumerate() {
            let k = _mm256_set1_epi32(*k as i32);
            for g in 0..G {
                for h in 0..2 {
                    acc[g][r][h] =
                        _mm256_add_epi32(acc[g][r][h], _mm256_mullo_epi32(sub[g][r][h], k));
                }
            }
        }
    }
    acc
}

/// As `x86_vnni_k4_sums::sums`.
#[target_feature(enable = "avx512f,avx512vl,avx512vnni,avx2")]
pub(super) fn sums_narrow<const G: usize>(
    q: &[u8],
    len: usize,
    facts: &[Facts],
    b: usize,
    p: [&[i8]; G],
    c: &mut [[i32; T * T]],
) {
    let packed: [Packed; G] =
        core::array::from_fn(|g| p[g][..64 * 64].as_chunks().0.try_into().expect("4096 bytes"));
    for first in (0..T).step_by(R) {
        let runs = core::array::from_fn(|r| {
            let from = (first + r) * len + 256 * b;
            q[from..from + 256].as_chunks().0.try_into().expect("256 nibbles")
        });
        let sc = core::array::from_fn(|r| facts[first + r].0 .0);
        for (g, rows) in two::<G>(runs, sc, packed).iter().enumerate() {
            for (r, halves) in rows.iter().enumerate() {
                for (h, v) in halves.iter().enumerate() {
                    let at = T * (first + r) + 8 * h;
                    let tile = &mut c[g][at..at + 8];
                    // SAFETY: `tile` is eight writable i32, as the store
                    // writes, and the store has no alignment rule.
                    unsafe { _mm256_storeu_si256(tile.as_mut_ptr().cast(), *v) };
                }
            }
        }
    }
}
