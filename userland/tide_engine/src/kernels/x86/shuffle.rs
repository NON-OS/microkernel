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
//! A byte shuffle by a register, kept as the one instruction it names.

use core::arch::asm;
use core::arch::x86_64::__m256i;

/// `_mm256_shuffle_epi8(table, ctl)` as one vpshufb. When `ctl` is a
/// constant that repeats one word, as a scale spread to every lane is,
/// LLVM lowers the shuffle to a shift and a word broadcast: two uops on
/// port 5 where vpshufb is one on port 1 or 5. The Q4_K block sums spread
/// eight scales a block, and those shuffles were the port that bound them.
#[target_feature(enable = "avx2")]
#[inline]
pub(in crate::kernels) fn shuffle_bytes(table: __m256i, ctl: __m256i) -> __m256i {
    let out: __m256i;
    // SAFETY: vpshufb reads the two registers given and writes the one
    // returned; it touches no memory, stack or flags, and AVX2, enabled
    // for this function, is the extension that defines it on 256 bits.
    unsafe {
        asm!(
            "vpshufb {o}, {t}, {c}",
            o = lateout(ymm_reg) out,
            t = in(ymm_reg) table,
            c = in(ymm_reg) ctl,
            options(pure, nomem, nostack, preserves_flags),
        )
    };
    out
}
