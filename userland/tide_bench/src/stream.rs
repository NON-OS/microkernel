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
//! Weight rows for timing kernels: bytes that read as blocks of a format,
//! The machine read bandwidth, as a stream test measures it: every thread
//! reads its own share of a buffer far past any cache once, 64 bytes at a
//! time into four independent sums, so the loads and not the adds set the
//! pace. On x86-64 with AVX2 the loads are 32-byte vector loads.

use std::time::Instant;

/// Runs a buffer is read, the best kept: a shared machine only slows one.
const TRIES: usize = 5;

/// Bytes a second, all `threads` reading their share of `m` once.
pub fn read(m: &[u8], threads: usize) -> f64 {
    let per = m.len().div_ceil(threads).next_multiple_of(64);
    let secs = (0..TRIES)
        .map(|_| {
            let t = Instant::now();
            std::thread::scope(|s| {
                for part in m.chunks(per) {
                    s.spawn(move || std::hint::black_box(sum(part)));
                }
            });
            t.elapsed().as_secs_f64()
        })
        .fold(f64::INFINITY, f64::min);
    m.len() as f64 / secs
}

fn sum(part: &[u8]) -> u64 {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: the CPU has AVX2, checked on the line above.
        return unsafe { sum_avx2(part) };
    }
    let mut acc = [0u64; 4];
    for c in part.chunks_exact(32) {
        for (a, w) in acc.iter_mut().zip(c.chunks_exact(8)) {
            *a = a.wrapping_add(u64::from_le_bytes(w.try_into().unwrap_or([0; 8])));
        }
    }
    acc.iter().fold(0, |x, y| x.wrapping_add(*y))
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn sum_avx2(part: &[u8]) -> u64 {
    use core::arch::x86_64::*;
    let mut acc = [_mm256_setzero_si256(); 4];
    let mut at = 0;
    while at + 128 <= part.len() {
        for (k, a) in acc.iter_mut().enumerate() {
            // SAFETY: `at + 32 k + 32` is within `part`; no alignment rule.
            let v = unsafe { _mm256_loadu_si256(part.as_ptr().add(at + 32 * k).cast()) };
            *a = _mm256_add_epi64(*a, v);
        }
        at += 128;
    }
    let mut out = [0u64; 16];
    for (k, a) in acc.iter().enumerate() {
        // SAFETY: `out[4 k..]` holds 32 writable bytes; no alignment rule.
        unsafe { _mm256_storeu_si256(out[4 * k..].as_mut_ptr().cast(), *a) };
    }
    out.iter().fold(0, |x, y| x.wrapping_add(*y))
}
