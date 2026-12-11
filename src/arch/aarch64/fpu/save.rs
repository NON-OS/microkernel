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

//! Stores the FP and SIMD registers into an `FpSimdContext` through the
//! `aarch64_fpu_save` assembly routine.

use super::context::FpSimdContext;

extern "C" {
    fn aarch64_fpu_save(ctx: *mut FpSimdContext);
}

/// Stores this CPU FP registers into `ctx`.
///
/// # Safety
/// FP/SIMD access is enabled (CPACR_EL1.FPEN) on this CPU, so the register reads do not trap.
pub unsafe fn save(ctx: &mut FpSimdContext) {
    // SAFETY: the assembly stores exactly one FpSimdContext at `ctx`, an exclusive
    // borrow of one; the unit is on (this fn contract).
    unsafe { aarch64_fpu_save(ctx as *mut FpSimdContext) }
}
