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

//! Five threads of this capsule each ask MkCapsuleVerify to copy artifacts
//! at their bound, side by side (NKA-2026-001). Each call copied up to 16
//! MiB of kernel heap, and nothing counted the calls in flight together, so
//! enough of them took the heap to its floor. Now at most two calls at their
//! bound are held at once; a third is refused ENOMEM before it copies.

use core::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};

use nonos_libc::{mk_capsule_verify, slice::service::mmap_fresh, mk_yield, CapsuleVerifyRequest, CapsuleVerifySummary, WorkerSeat};

use crate::line::{counted, escaped_counted, note};

const CALLS: usize = 5;
const ELF: usize = 16 * 1024 * 1024;
const RECORD: usize = 64 * 1024;
const TRAILER: usize = 260 * 1024;
const BUFFER: usize = ELF + 2 * RECORD + TRAILER;
const ENOMEM: i64 = -12;
/// Not yet answered.
const PENDING: i64 = i64::MIN;

static SEATS: [WorkerSeat; CALLS] = [const { WorkerSeat::new() }; CALLS];
static ANSWERS: [AtomicI64; CALLS] = [const { AtomicI64::new(PENDING) }; CALLS];
static READY: AtomicUsize = AtomicUsize::new(0);
static GO: AtomicBool = AtomicBool::new(false);
static BASE: AtomicUsize = AtomicUsize::new(0);

fn call(i: usize) {
    READY.fetch_add(1, Ordering::AcqRel);
    while !GO.load(Ordering::Acquire) {
        mk_yield();
    }
    let base = BASE.load(Ordering::Acquire) as u64;
    let req = CapsuleVerifyRequest {
        elf_ptr: base,
        cert_ptr: base + ELF as u64,
        manifest_ptr: base + (ELF + RECORD) as u64,
        trailer_ptr: base + (ELF + 2 * RECORD) as u64,
        elf_len: ELF as u32,
        cert_len: RECORD as u32,
        manifest_len: RECORD as u32,
        trailer_len: TRAILER as u32,
    };
    let mut out = CapsuleVerifySummary::zeroed();
    ANSWERS[i].store(mk_capsule_verify(&req, &mut out), Ordering::Release);
}

pub fn copy_flood() {
    // Read and write, private and anonymous: the zeroes every call copies.
    let base = mmap_fresh(BUFFER, (0x3) as u32).unwrap_or_else(|e| e as *mut u8) as i64;
    if base <= 0 {
        note(b"[ATTACK-NOTE] copy-flood: no buffer to copy from, nothing was tried\n");
        return;
    }
    BASE.store(base as usize, Ordering::Release);
    let started = (0..CALLS).filter(|&i| SEATS[i].spawn(call, i).is_ok()).count();
    if started < CALLS {
        note(b"[ATTACK-NOTE] copy-flood: fewer than five threads started, nothing was tried\n");
        GO.store(true, Ordering::Release);
        return;
    }
    while READY.load(Ordering::Acquire) < CALLS {
        mk_yield();
    }
    GO.store(true, Ordering::Release);
    while ANSWERS.iter().any(|a| a.load(Ordering::Acquire) == PENDING) {
        mk_yield();
    }
    let refused = ANSWERS.iter().filter(|a| a.load(Ordering::Acquire) == ENOMEM).count() as u64;
    if refused > 0 {
        counted(
            b"copy-flood",
            b"five threads' MkCapsuleVerify at the bound side by side, ENOMEM before any copy for",
            refused,
            b"of 5",
        );
    } else {
        escaped_counted(b"copy-flood", b"calls at the bound copied side by side, none refused ENOMEM:", CALLS as u64, b"of 5");
    }
}
