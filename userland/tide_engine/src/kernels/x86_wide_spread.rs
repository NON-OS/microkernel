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
//! The 512-bit K-quant kernels' scale vectors. The scales of a block are widened
//! to i16 once, into the low lanes of one register, and each 64-byte step
//! vector is one vpermw of it: lane l of the maddubs pair sums of the step takes
//! the scale of the group its bytes came from. Building the vector a scale
//! at a time costs a byte extract, a move and a broadcast for each.

use core::arch::x86_64::{__m512i, _mm512_loadu_si512, _mm512_permutexvar_epi16};

/// Q6_K step c (bytes 64c..64c+63, groups 4c..4c+3 of 16 bytes): pair-sum
/// lane l, from bytes 2l and 2l+1, is in group 4c + l/8.
static Q6_K: [[u16; 32]; 4] = {
    let mut out = [[0u16; 32]; 4];
    let mut c = 0;
    while c < 4 {
        let mut l = 0;
        while l < 32 {
            out[c][l] = (4 * c + l / 8) as u16;
            l += 1;
        }
        c += 1;
    }
    out
};

/// Q4_K step c (32 nibble bytes, groups 2c and 2c+1 of 32 values): pair-sum
/// lane l is in group 2c + l/16.
static Q4_K: [[u16; 32]; 4] = {
    let mut out = [[0u16; 32]; 4];
    let mut c = 0;
    while c < 4 {
        let mut l = 0;
        while l < 32 {
            out[c][l] = (2 * c + l / 16) as u16;
            l += 1;
        }
        c += 1;
    }
    out
};

/// Step `c` scales for a Q6_K block whose sixteen scales are in the low
/// i16 lanes of `scales`.
#[target_feature(enable = "avx512f,avx512bw")]
pub(super) fn q6_k(scales: __m512i, c: usize) -> __m512i {
    spread(&Q6_K[c], scales)
}

/// Step `c` scales for a Q4_K block whose eight scales are in the low
/// i16 lanes of `scales`.
#[target_feature(enable = "avx512f,avx512bw")]
pub(super) fn q4_k(scales: __m512i, c: usize) -> __m512i {
    spread(&Q4_K[c], scales)
}

#[target_feature(enable = "avx512f,avx512bw")]
fn spread(index: &[u16; 32], scales: __m512i) -> __m512i {
    // SAFETY: `index` is 64 readable bytes, and the load has no alignment rule.
    let index = unsafe { _mm512_loadu_si512(index.as_ptr().cast()) };
    _mm512_permutexvar_epi16(index, scales)
}
