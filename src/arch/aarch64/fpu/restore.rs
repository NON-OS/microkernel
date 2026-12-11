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

//! Loads the FP and SIMD registers from an `FpSimdContext` through the
//! `aarch64_fpu_restore` assembly routine.

use super::context::FpSimdContext;

extern "C" {
    fn aarch64_fpu_restore(ctx: *const FpSimdContext);
}

/// Loads the FP registers of this CPU from `ctx`.
///
/// # Safety
/// FP/SIMD access is enabled (CPACR_EL1.FPEN) on this CPU, so the register writes do not trap.
pub unsafe fn restore(ctx: &FpSimdContext) {
    // SAFETY: the assembly reads exactly one FpSimdContext at `ctx`, a shared borrow
    // of one; the unit is on (this fn contract).
    unsafe { aarch64_fpu_restore(ctx as *const FpSimdContext) }
}
