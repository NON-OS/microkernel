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

#![no_std]
#![no_main]

#[cfg(target_arch = "aarch64")]
extern crate alloc;

#[cfg(target_arch = "aarch64")]
mod el0_bench;
#[cfg(target_arch = "aarch64")]
mod sme_el0;
#[cfg(target_arch = "aarch64")]
mod tide_class;

use nonos_libc::{
    mk_exit, mk_getpid, mk_job, mk_time_millis, slice::bytes::debug_line, syscall_raw,
    JOB_CONTINUE, JOB_STOP,
};

const BAD_TAG: i64 = 0x2144_4142;
const MDBG_TAG: i64 = 0x4742_444d;
// Retired syscall tags: CryptoSign, DebugLog, AdminModLoad, and
// GraphicsSurfaceCreate. They were removed from the ABI and must now
// resolve as unknown tags and return -ENOSYS like any other dead number.
const RETIRED: [i64; 4] = [0x4E47_5343, 0x474F_4C44, 0x444F_4D41, 0x5243_5347];
const PASS: &[u8] = b"[SYSCALL-PROOF] PASS time-loop invalid-number invalid-pointer invalid-size retired-enosys job-refused\n";
const FAIL_LOOP: &[u8] = b"[SYSCALL-PROOF] FAIL loop\n";
const FAIL_NUMBER: &[u8] = b"[SYSCALL-PROOF] FAIL invalid-number\n";
const FAIL_POINTER: &[u8] = b"[SYSCALL-PROOF] FAIL invalid-pointer\n";
const FAIL_SIZE: &[u8] = b"[SYSCALL-PROOF] FAIL invalid-size\n";
const FAIL_RETIRED: &[u8] = b"[SYSCALL-PROOF] FAIL retired-enosys\n";
const FAIL_JOB: &[u8] = b"[SYSCALL-PROOF] FAIL job-refused\n";
const EPERM: i64 = -1;
const EINVAL: i64 = -22;

/*
 * MkJob from CPL 3, every case one this capsule must be refused: it has no
 * children. The argument checks come before any lookup (a pid wider than 32
 * bits, an op other than 1 or 2), and then every pid that is not the
 * the child of caller gets the same EPERM: init, itself, and a pid nothing holds.
 */
fn job_refused() -> bool {
    let me = mk_getpid();
    if me == 0 {
        return false;
    }
    let unused = u32::MAX as u64 - 1;
    let cases: [(u64, u64, i64); 7] = [
        (1 << 32, JOB_STOP, EINVAL),
        (1, 0, EINVAL),
        (1, 3, EINVAL),
        (1, JOB_STOP, EPERM),
        (1, JOB_CONTINUE, EPERM),
        (me as u64, JOB_STOP, EPERM),
        (unused, JOB_STOP, EPERM),
    ];
    cases.iter().all(|&(pid, op, want)| mk_job(pid, op) == want)
}

/// # Safety
/// The kernel enters here once, on the fresh stack of the capsule.
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    for _ in 0..1024 {
        if mk_time_millis() < 0 {
            let _ = debug_line(&FAIL_LOOP);
            mk_exit(1);
        }
    }
    // SAFETY: BAD_TAG reads every argument as a number (ids, flags, ports, firmware addresses),
    // none as an address in this process.
    if unsafe { syscall_raw(BAD_TAG, [0; 6]) } != -38 {
        let _ = debug_line(&FAIL_NUMBER);
        mk_exit(2);
    }
    // SAFETY: address 1 is never mapped in this process, so the read of the kernel is refused (EFAULT)
    // before any byte is read.
    if unsafe { syscall_raw(MDBG_TAG, [1, 8, 0, 0, 0, 0]) } != -14 {
        let _ = debug_line(&FAIL_POINTER);
        mk_exit(3);
    }
    // SAFETY: MkDebug only reads, and refuses a line over 256 bytes before it does (EINVAL);
    // nothing is written.
    if unsafe { syscall_raw(MDBG_TAG, [PASS.as_ptr() as u64, 257, 0, 0, 0, 0]) } != -22 {
        let _ = debug_line(&FAIL_SIZE);
        mk_exit(4);
    }
    let mut i = 0;
    while i < RETIRED.len() {
        // SAFETY: RETIRED[i] reads every argument as a number (ids, flags, ports, firmware
        // addresses), none as an address in this process.
        if unsafe { syscall_raw(RETIRED[i], [0; 6]) } != -38 {
            let _ = debug_line(&FAIL_RETIRED);
            mk_exit(5);
        }
        i += 1;
    }
    if !job_refused() {
        let _ = debug_line(&FAIL_JOB);
        mk_exit(6);
    }
    let _ = debug_line(&PASS);
    #[cfg(target_arch = "aarch64")]
    sme_el0::run();
    #[cfg(target_arch = "aarch64")]
    tide_class::run();
    #[cfg(target_arch = "aarch64")]
    el0_bench::run();
    mk_exit(0)
}
