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

//! `call_on_stack` for aarch64: switches SP to the aligned verify stack,
//! saving the SP of the caller there, calls the trampoline through x16 and
//! restores SP.

use super::dedicated::{trampoline, VerifyCall};

/// The SP of the caller is kept on the verify stack itself, below its top,
/// and taken back from there: x19 would do, but the asm cannot name a
/// callee-saved register the compiler may be using. BLR through x16 lands
/// on the `bti c` the trampoline starts with.
pub(super) unsafe fn call_on_stack(call: &VerifyCall, stack_top: usize) -> i32 {
    let rc: u64;
    // SAFETY: `stack_top` is the top of VERIFY_STACK, which the caller
    // holds locked, so nothing else runs on it; it is 16-byte aligned
    // below. The trampoline is an extern "C" function that returns, the
    // C ABI caller-saved registers are declared clobbered, and SP is
    // restored from the slot written before the call.
    unsafe {
        core::arch::asm!(
            "mov x9, sp",
            "and x10, x10, #~15",
            "mov sp, x10",
            "sub sp, sp, #16",
            "str x9, [sp]",
            "blr x16",
            "ldr x9, [sp]",
            "mov sp, x9",
            // x10 is rounded down in place and x16 is the callee to
            // use, so both are declared written.
            inout("x10") stack_top => _,
            inout("x16") trampoline as unsafe extern "C" fn(*const VerifyCall) -> i32 as usize => _,
            inout("x0") call as *const VerifyCall as u64 => rc,
            clobber_abi("C"),
        );
    }
    rc as u32 as i32
}
