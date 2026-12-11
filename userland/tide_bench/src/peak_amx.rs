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
//! The limit of AMX on one core: tdpbusd into six independent 16 x 16 sums,
//! each a 16 x 64 byte tile by a 64 x 16 one (16 384 products), back to
//! back. The tiles load once; the loop runs the multiplier alone.

use core::arch::asm;
use std::time::Instant;

/// Products of one tdpbusd.
const PER: u64 = 16 * 16 * 64;
/// tdpbusd a timed loop runs, six an iteration.
const LOOPS: u64 = 1_800_000;

#[repr(C, align(64))]
struct Config([u8; 64]);

/// Products a second, or None when the process holds no tile state.
pub fn amx() -> Option<f64> {
    tide_bench_amx_granted()?;
    let mut c = Config([0; 64]);
    c.0[0] = 1;
    for t in 0..8 {
        c.0[16 + 2 * t..18 + 2 * t].copy_from_slice(&64u16.to_le_bytes());
        c.0[48 + t] = 16;
    }
    let bytes = [1u8; 1024];
    let t = Instant::now();
    // SAFETY: the kernel granted the tile state (checked above); `c` is the
    // 64 aligned bytes ldtilecfg reads, `bytes` the 16 rows of 64 bytes each
    // tileloadd reads, and the tiles are released before the block ends.
    unsafe {
        asm!(
            "ldtilecfg [{c}]",
            "tileloadd tmm6, [{b} + {w}*1]",
            "tileloadd tmm7, [{b} + {w}*1]",
            ".irp i,0,1,2,3,4,5", "tilezero tmm\\i", ".endr",
            "2:",
            ".irp i,0,1,2,3,4,5", "tdpbusd tmm\\i, tmm6, tmm7", ".endr",
            "dec {n}", "jnz 2b",
            "tilerelease",
            c = in(reg) c.0.as_ptr(), b = in(reg) bytes.as_ptr(), w = in(reg) 64usize,
            n = inout(reg) LOOPS / 6 => _,
            options(nostack, readonly),
        )
    };
    Some((LOOPS * PER) as f64 / t.elapsed().as_secs_f64())
}

/// Some when this process may use the tiles, asking Linux first.
fn tide_bench_amx_granted() -> Option<()> {
    crate::table(tide_engine::CpuClass::X86Amx).map(|_| ())
}
