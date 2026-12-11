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

use spin::Mutex;

#[cfg(target_arch = "aarch64")]
use super::aarch64::call_on_stack;
use super::ffi;
use super::PUBLICKEY_BYTES;
#[cfg(target_arch = "x86_64")]
use super::x86_64::call_on_stack;

const VERIFY_STACK_SIZE: usize = 256 * 1024;

#[repr(align(16))]
struct VerifyStack([u8; VERIFY_STACK_SIZE]);

static VERIFY_STACK: Mutex<VerifyStack> = Mutex::new(VerifyStack([0; VERIFY_STACK_SIZE]));

#[repr(C)]
pub(super) struct VerifyCall {
    sig: *const u8,
    siglen: usize,
    msg: *const u8,
    msglen: usize,
    pk: *const u8,
}

/// # Safety
/// `call` points at a live VerifyCall whose pointers are valid for their
/// lengths (verify builds it from borrowed slices).
pub(super) unsafe extern "C" fn trampoline(call: *const VerifyCall) -> i32 {
    // SAFETY: the contract of this fn: `call` is live for the call.
    let call = unsafe { &*call };
    // SAFETY: the pointers and lengths come from borrowed slices that
    // outlive the call (this fn contract), the key PUBLICKEY_BYTES long.
    unsafe { ffi::verify(call.sig, call.siglen, call.msg, call.msglen, call.pk) }
}

pub(super) fn verify(sig: &[u8], msg: &[u8], pk: &[u8; PUBLICKEY_BYTES]) -> i32 {
    let _irq = crate::interrupts::disable_interrupts_guard();
    let mut stack = VERIFY_STACK.lock();
    let top = stack.0.as_mut_ptr() as usize + VERIFY_STACK_SIZE;
    let call = VerifyCall {
        sig: sig.as_ptr(),
        siglen: sig.len(),
        msg: msg.as_ptr(),
        msglen: msg.len(),
        pk: pk.as_ptr(),
    };
    // SAFETY: `top` is the top of VERIFY_STACK, held locked with interrupts
    // off, so nothing else runs on it; `call` is a live local built from the
    // borrowed slices, which outlive the call.
    unsafe { call_on_stack(&call, top) }
}
