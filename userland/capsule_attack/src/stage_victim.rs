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

//! The thread the kill tests of a later record end (stage_kill.rs,
//! stage_selfkill.rs): it asks MkCapsuleVerify to take an image of 16 MiB,
//! the open bound, and a sibling kills it partway. In the first release the
//! call copies to the heap under the hold of NKA-2026-001 and the teardown
//! of the thread gives the copies back; in the later record that moves the
//! call into the stage books it stages in frames, and the kill leaves a
//! dying run the drain zeroes and frees. Either way nothing may stay.

use core::sync::atomic::{AtomicUsize, Ordering};

use nonos_libc::slice::service::mmap_fresh;
use nonos_libc::WorkerSeat;
use nonos_libc::{mk_capsule_verify, mk_kill, CapsuleVerifyRequest, CapsuleVerifySummary};

use crate::stage_asker::reaped;
use crate::stage_mem::pause;

const ELF: usize = 16 * 1024 * 1024;
const RECORD: usize = 64 * 1024;
const TRAILER: usize = 260 * 1024;
const BUFFER: usize = ELF + 2 * RECORD + TRAILER;
/// Read and write, private and anonymous: the zeroes each call copies.
const PROT_RW: u32 = 0x3;
const SIGKILL: u64 = 9;

static BASE: AtomicUsize = AtomicUsize::new(0);
static VICTIM: WorkerSeat = WorkerSeat::new();

/// Map the buffer the calls copy from, once, and make one whole call over
/// it, so the frames behind it are in place before a test reads the free
/// count; false if there is no buffer.
pub fn ready() -> bool {
    if BASE.load(Ordering::Acquire) != 0 {
        return true;
    }
    match mmap_fresh(BUFFER, PROT_RW) {
        Ok(p) if !p.is_null() => {
            BASE.store(p as usize, Ordering::Release);
            call(0);
            true
        }
        _ => false,
    }
}

fn call(_: usize) {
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
    let _ = mk_capsule_verify(&req, &mut out);
}

/// One round: start the call, kill its thread `delay_ms` later and wait for
/// it to leave its seat. None if no thread started, else whether it left.
pub fn strike(delay_ms: u64) -> Option<bool> {
    if BASE.load(Ordering::Acquire) == 0 {
        return None;
    }
    let tid = VICTIM.spawn(call, 0).ok()?;
    pause(delay_ms);
    let _ = mk_kill(u64::from(tid), SIGKILL);
    Some(reaped(&VICTIM))
}
