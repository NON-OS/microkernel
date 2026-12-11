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
//! The limits the products of a kernel class meet on one core: the clock, from a
//! chain of dependent multiplies, and each class byte multiplier run back
//! to back with no dependence between results, so its rate is the units'
//! throughput and not any latency: vpmaddubsw for AVX2 and AVX-512BW,
//! vpdpbusd for VNNI. The widening of a kernel and adds come on top, so this
//! is the bound no kernel of the class passes. AMX is in `peak_amx`.

use core::arch::asm;
use std::hint::black_box;
use std::time::Instant;

/// Iterations of each timed loop.
const LOOPS: u64 = 50_000_000;

/// Cycles a second, from LOOPS x 8 dependent imuls of three cycles each;
/// adds of a constant would not do, as a core may fold them at rename.
pub fn hz() -> f64 {
    let t = Instant::now();
    let mut x = black_box(3u64);
    // SAFETY: register arithmetic only; reads and writes no memory.
    unsafe {
        asm!(
            "2:",
            ".rept 8", "imul {x}, {x}", ".endr",
            "dec {n}", "jnz 2b",
            x = inout(reg) x, n = inout(reg) LOOPS => _,
            options(nomem, nostack),
        )
    };
    black_box(x);
    (LOOPS * 8 * 3) as f64 / t.elapsed().as_secs_f64()
}

/// A timed loop of `body` (LOOPS times, `n` multiplies of `per` products) with every register of the
/// `ymm` or `zmm` file declared clobbered, in products a second.
macro_rules! peak {
    ($name:ident, $feat:literal, $per:literal, $n:literal, $body:literal, $($r:tt)+) => {
        /// # Safety
        /// The CPU has the features the function enables.
        #[target_feature(enable = $feat)]
        pub unsafe fn $name() -> f64 {
            let t = Instant::now();
            // SAFETY: register arithmetic only; every vector register it
            // writes is declared clobbered, and it touches no memory.
            unsafe {
                asm!("2:", $body, "dec {n}", "jnz 2b", n = inout(reg) LOOPS => _,
                    $(out($r) _,)+ options(nomem, nostack))
            };
            (LOOPS * $n * $per) as f64 / t.elapsed().as_secs_f64()
        }
    };
}

// The multiplier alone: vpmaddubsw eight results a loop depend on
// nothing before them; the 24 sums of vpdpbusd, independent of each other, are
// more than its latency times its issue rate.
peak!(avx2, "avx2", 32, 8,
    ".irp i,0,1,2,3,4,5,6,7\nvpmaddubsw ymm\\i, ymm14, ymm15\n.endr",
    "ymm0" "ymm1" "ymm2" "ymm3" "ymm4" "ymm5" "ymm6" "ymm7" "ymm14" "ymm15");
peak!(avx512, "avx512f,avx512bw", 64, 8,
    ".irp i,0,1,2,3,4,5,6,7\nvpmaddubsw zmm\\i, zmm14, zmm15\n.endr",
    "zmm0" "zmm1" "zmm2" "zmm3" "zmm4" "zmm5" "zmm6" "zmm7" "zmm14" "zmm15");
peak!(vnni, "avx512f,avx512vnni", 64, 24,
    ".irp i,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23\nvpdpbusd zmm\\i, zmm30, zmm31\n.endr",
    "zmm0" "zmm1" "zmm2" "zmm3" "zmm4" "zmm5" "zmm6" "zmm7" "zmm8" "zmm9" "zmm10" "zmm11" "zmm12" "zmm13" "zmm14" "zmm15" "zmm16" "zmm17" "zmm18" "zmm19" "zmm20" "zmm21" "zmm22" "zmm23" "zmm30" "zmm31");
