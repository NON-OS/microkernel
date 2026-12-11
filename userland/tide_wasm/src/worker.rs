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
//! The worker side of `threads`: taking chunks of the job in hand, and
//! the loop a worker instance parks in between jobs.

use crate::threads::{Work, CLOSED, COUNT, DONE, GEN, JOB, STATE, WORKERS};
use core::arch::wasm32::memory_atomic_wait32;
use core::sync::atomic::Ordering;

/// Takes chunks of the job in hand until none is left.
pub(crate) fn work() {
    loop {
        let s = STATE.load(Ordering::Acquire);
        let i = (s & CLOSED) as usize;
        if s & CLOSED == CLOSED || i >= COUNT.load(Ordering::Acquire) {
            return;
        }
        if STATE.compare_exchange_weak(s, s + 1, Ordering::AcqRel, Ordering::Acquire).is_err() {
            continue;
        }
        // SAFETY: the claim (acquire) follows the write of the job; chunk i
        // is a distinct part of the caller slice, held by no other thread.
        unsafe {
            let job = *JOB.0.get();
            let start = i * job.chunk_len;
            let len = job.chunk_len.min(job.len - start);
            let f = core::mem::transmute::<[usize; 2], &Work>(job.f);
            f(i, core::slice::from_raw_parts_mut(job.data.add(start), len));
        }
        DONE.fetch_add(1, Ordering::Release);
    }
}

/// A worker, once on each worker instance after its stack and thread-local
/// storage are set; it never returns.
#[no_mangle]
pub extern "C" fn tide_worker() {
    WORKERS.fetch_add(1, Ordering::AcqRel);
    let mut seen = GEN.load(Ordering::Acquire);
    loop {
        // SAFETY: `GEN` is a live, aligned u32 in shared memory; a worker
        // thread may wait.
        unsafe { memory_atomic_wait32(GEN.as_ptr().cast(), seen as i32, -1) };
        let now = GEN.load(Ordering::Acquire);
        if now != seen {
            seen = now;
            work();
        }
    }
}
