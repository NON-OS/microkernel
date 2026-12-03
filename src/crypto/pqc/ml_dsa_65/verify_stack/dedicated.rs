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

pub(super) unsafe extern "C" fn trampoline(call: *const VerifyCall) -> i32 {
    let call = unsafe { &*call };
    unsafe { ffi::verify(call.sig, call.siglen, call.msg, call.msglen, call.pk) }
}

pub(super) fn verify(
    sig: *const u8,
    siglen: usize,
    msg: *const u8,
    msglen: usize,
    pk: *const u8,
) -> i32 {
    let _irq = crate::interrupts::disable_interrupts_guard();
    let mut stack = VERIFY_STACK.lock();
    let top = stack.0.as_mut_ptr() as usize + VERIFY_STACK_SIZE;
    let call = VerifyCall { sig, siglen, msg, msglen, pk };
    unsafe { call_on_stack(&call, top) }
}
