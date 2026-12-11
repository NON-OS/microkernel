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

//! First entry to EL0: checks a `UserEntry` entry point, user stack and
//! kernel stack, then hands it to the `aarch64_enter_user` assembly routine.

use super::types::UserEntry;

extern "C" {
    fn aarch64_enter_user(ctx: *const UserEntry) -> !;
}

pub const SPSR_EL0T_INITIAL: u64 = 0;

const USER_VA_MAX: u64 = 0x0000_FFFF_FFFF_FFFF;

#[derive(Debug, Clone, Copy)]
pub enum EnterError {
    NonUserEntry,
    NonUserStack,
    NoKernelStack,
}

/// Leaves the kernel for `ctx` first entry at EL0.
///
/// # Safety
/// The user address space `ctx` runs in is loaded on this CPU, and
/// `ctx.kernel_sp` is the top of the kernel stack of this thread, mapped and
/// unused, for the traps that come back.
pub unsafe fn enter_user(ctx: &UserEntry) -> Result<core::convert::Infallible, EnterError> {
    if ctx.entry == 0 || ctx.entry > USER_VA_MAX {
        return Err(EnterError::NonUserEntry);
    }
    if ctx.user_sp == 0 || ctx.user_sp > USER_VA_MAX {
        return Err(EnterError::NonUserStack);
    }
    if ctx.kernel_sp == 0 {
        return Err(EnterError::NoKernelStack);
    }
    // SAFETY: entry and stack are user addresses and the kernel stack is set
    // (checked above), the address space and kernel stack are this fn
    // contract. The entry routine reads `ctx` and does not return.
    unsafe { aarch64_enter_user(ctx as *const _) }
}
