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
//! The stand-in: records every call, answers with `ANSWER`, and, when told
//! to, writes bytes at the address one argument carries, as the kernel would.

use std::cell::RefCell;

pub const N_MK_PROC_STAT: i64 = 1;
pub const N_MK_PROC_OUTPUT: i64 = 2;
pub const N_MK_PROC_INPUT: i64 = 3;
pub const N_MK_STDIN_READ: i64 = 4;
pub const N_MK_ARGS: i64 = 5;
pub const N_MK_DEBUG: i64 = 6;
pub const N_MK_STORE_READ: i64 = 7;
pub const N_MK_STORE_WRITE: i64 = 8;
pub const N_ADMIN_POLICY_PUSH: i64 = 9;
pub const N_GFX_DISPLAY_DIMENSIONS: i64 = 10;
pub const N_MK_SURFACE_ATTACH: i64 = 11;
pub const N_MK_SURFACE_REGISTER: i64 = 12;
pub const N_MK_INPUT_EVENT_WAIT: i64 = 13;
pub const N_MK_INPUT_EVENT_POST: i64 = 14;
pub const N_MK_INPUT_EVENT_DRAIN: i64 = 15;
pub const N_MK_SERVICE_REGISTER: i64 = 16;
pub const N_MK_SERVICE_LOOKUP: i64 = 17;
pub const N_MK_MMAP: i64 = 18;
pub const N_MK_PIO_GRANT: i64 = 19;
pub const N_MK_PIO_READ: i64 = 20;
pub const N_MK_IRQ_BIND: i64 = 21;
pub const N_MK_IRQ_POLL: i64 = 22;
pub const N_MK_IRQ_WAIT: i64 = 23;
pub const N_MK_DMA_MAP: i64 = 24;
pub const N_MK_DMA_IMPORT_SURFACE: i64 = 25;
pub const N_MK_MMIO_MAP: i64 = 26;
pub const N_MK_DEVICE_LIST: i64 = 27;
pub const N_MK_BOOT_FRAMEBUFFER: i64 = 28;
pub const N_MK_HV_POST: i64 = 29;
pub const N_MK_HV_RECV: i64 = 30;
pub const N_MK_HV_EVENTS: i64 = 31;
pub const N_MK_HV_BACKDOOR: i64 = 32;
pub const N_MK_PROC_SPAWN: i64 = 33;
pub const N_MK_CAPSULE_LOAD: i64 = 34;
pub const N_MK_THREAD_GROUP: i64 = 35;
pub const N_MK_CAP_CHECK: i64 = 36;
pub const N_MK_GETPID: i64 = 37;
pub const N_MK_WORKBENCH_CONSENT: i64 = 38;

thread_local! {
    pub static SEEN: RefCell<Vec<(i64, [u64; 6])>> = const { RefCell::new(Vec::new()) };
    pub static ANSWER: RefCell<i64> = const { RefCell::new(0) };
    pub static WRITES: RefCell<Vec<(usize, Vec<u8>)>> = const { RefCell::new(Vec::new()) };
    /// Bytes to read at the address in argument 0, as the kernel would.
    pub static READ_LEN: RefCell<usize> = const { RefCell::new(0) };
    pub static READ: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// # Safety
///
/// Every address `WRITES` names an argument for must be live and writable
/// for the bytes written there, and with `READ_LEN` set argument 0 must be
/// readable for that many; the tests only name what the code under test
/// hands the kernel.
pub unsafe fn call_raw(num: i64, args: [u64; 6]) -> i64 {
    SEEN.with(|s| s.borrow_mut().push((num, args)));
    for (at, bytes) in WRITES.with(|w| w.borrow().clone()) {
        if args[at] != 0 {
            // SAFETY: by this function contract the address in `args[at]`
            // is an output at least `bytes.len()` long, as the kernel is.
            unsafe {
                core::ptr::copy_nonoverlapping(bytes.as_ptr(), args[at] as *mut u8, bytes.len())
            };
        }
    }
    let n = READ_LEN.with(|r| *r.borrow());
    if n != 0 && args[0] != 0 {
        // SAFETY: by this function contract argument 0 then names an input
        // at least `n` bytes long, as the kernel is.
        let got = unsafe { core::slice::from_raw_parts(args[0] as *const u8, n) }.to_vec();
        READ.with(|r| *r.borrow_mut() = got);
    }
    ANSWER.with(|a| *a.borrow())
}

/// Read `n` bytes at argument 0 on each call from now; 0 stops.
pub fn read_arg0(n: usize) {
    READ_LEN.with(|r| *r.borrow_mut() = n);
}

pub fn read() -> Vec<u8> {
    READ.with(|r| r.borrow().clone())
}

pub fn calls() -> usize {
    SEEN.with(|s| s.borrow().len())
}

pub fn last() -> (i64, [u64; 6]) {
    SEEN.with(|s| *s.borrow().last().expect("a call"))
}

pub fn answer(rc: i64) {
    ANSWER.with(|a| *a.borrow_mut() = rc);
}

pub fn writes(w: Vec<(usize, Vec<u8>)>) {
    WRITES.with(|x| *x.borrow_mut() = w);
}
