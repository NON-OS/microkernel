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

//! `restore`: loads the FP registers of this hart from an `FpContext` through
//! assembly; the unit must be on.

use super::context::FpContext;

extern "C" {
    fn riscv64_fpu_restore(ctx: *const FpContext);
}

/// Loads the FP registers of this CPU from `ctx`.
///
/// # Safety
/// The FP unit is on (sstatus.FS not Off) on this CPU, so the register writes do not trap.
pub unsafe fn restore(ctx: &FpContext) {
    // SAFETY: the assembly reads exactly one FpContext at `ctx`, a shared borrow
    // of one; the unit is on (this fn contract).
    unsafe { riscv64_fpu_restore(ctx as *const FpContext) }
}
