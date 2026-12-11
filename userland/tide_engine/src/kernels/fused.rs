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
//! The one of the attention rounding for `a * b + c`: a fused multiply-add,
//! the exact product added and the sum rounded once, to nearest, ties to
//! even. Every class fuses at the same points (each step of `dot8` eight
//! running sums, and each key term of the weighing) in the same order,
//! by its own instruction where it has one, so every class gives the same
//! bits. IEEE 754 fixes the result of every finite and infinite input; a
//! The payload of NaN is not part of the contract.

/// `a * b + c` rounded once: The FMADD of AArch64, which every AArch64 core
/// has, or else libm `fmaf` built without its machine-specific paths
/// (`default-features = false`), a software fused multiply-add rounded
/// as the instruction rounds (tested against an exact reference in
/// tide_engine_proofs, `fused_fma`).
#[inline]
pub fn fma(a: f32, b: f32, c: f32) -> f32 {
    #[cfg(target_arch = "aarch64")]
    {
        let r: f32;
        // SAFETY: FMADD reads three FP registers and writes one; it touches
        // no memory and no flags the compiler relies on.
        unsafe {
            core::arch::asm!("fmadd {r:s}, {a:s}, {b:s}, {c:s}", r = out(vreg) r, a = in(vreg) a,
                b = in(vreg) b, c = in(vreg) c, options(pure, nomem, nostack));
        }
        r
    }
    #[cfg(not(target_arch = "aarch64"))]
    libm::fmaf(a, b, c)
}
