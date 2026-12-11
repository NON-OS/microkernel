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
//! The threaded build: workers that share the memory of this module, each an
//! instance of the module on its own stack, parked in `tide_worker` on an
//! atomic wait. A matmul hands its chunks out through one shared job: the
//! calling thread publishes it, wakes the workers, takes chunks itself
//! and spins until every chunk is done (the main thread of a page may not
//! wait). Each chunk is the same arithmetic on whichever thread takes it,
//! so the tokens are those of one thread.

use core::arch::wasm32::memory_atomic_notify;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering};
use tide_engine::pool::Pool;

pub(crate) type Work = dyn Fn(usize, &mut [f32]) + Sync;

#[derive(Clone, Copy)]
pub(crate) struct Job {
    pub(crate) data: *mut f32,
    pub(crate) len: usize,
    pub(crate) chunk_len: usize,
    /// The caller closure, as the two words of its pointer.
    pub(crate) f: [usize; 2],
}

/// The job in hand; written only while `STATE` is closed.
pub(crate) struct Slot(pub(crate) UnsafeCell<Job>);

// SAFETY: the caller writes the job while `STATE` is closed and opens it
// after (release); a worker reads it only once its compare-and-swap on an
// open `STATE` claimed a chunk (acquire), and the job is not written again
// until that chunk is done, so a read never meets a write.
unsafe impl Sync for Slot {}

/// The job generation in the high 32 bits, the next chunk in the low ones;
/// `CLOSED` there while a job is being written.
pub(crate) static STATE: AtomicU64 = AtomicU64::new(CLOSED);
pub(crate) const CLOSED: u64 = u32::MAX as u64;

pub(crate) static JOB: Slot =
    Slot(UnsafeCell::new(Job { data: core::ptr::null_mut(), len: 0, chunk_len: 1, f: [0; 2] }));
pub(crate) static GEN: AtomicU32 = AtomicU32::new(0);
pub(crate) static COUNT: AtomicUsize = AtomicUsize::new(0);
pub(crate) static DONE: AtomicUsize = AtomicUsize::new(0);
pub(crate) static WORKERS: AtomicUsize = AtomicUsize::new(0);

/// The pool of the parked workers, or one thread when there are none.
pub struct Workers;

impl Pool for Workers {
    fn chunks(&self, data: &mut [f32], chunk_len: usize, f: &(dyn Fn(usize, &mut [f32]) + Sync)) {
        let n = data.len().div_ceil(chunk_len.max(1));
        if n <= 1 || WORKERS.load(Ordering::Acquire) == 0 {
            data.chunks_mut(chunk_len.max(1)).enumerate().for_each(|(i, c)| f(i, c));
            return;
        }
        // Close: a claim on the last job now fails its compare-and-swap.
        let gen = (STATE.load(Ordering::Acquire) >> 32) + 1;
        STATE.store(gen << 32 | CLOSED, Ordering::Release);
        // SAFETY: `STATE` is closed and every chunk of the last job is done
        // (this call waited for it), so no worker reads the slot; the
        // lifetime is erased only until this call returns, after every
        // chunk is done.
        unsafe {
            let f = core::mem::transmute::<&(dyn Fn(usize, &mut [f32]) + Sync), [usize; 2]>(f);
            *JOB.0.get() = Job { data: data.as_mut_ptr(), len: data.len(), chunk_len, f };
        }
        COUNT.store(n, Ordering::Relaxed);
        DONE.store(0, Ordering::Relaxed);
        STATE.store(gen << 32, Ordering::Release);
        GEN.fetch_add(1, Ordering::Release);
        // SAFETY: `GEN` is a live, aligned u32 in this memory.
        unsafe { memory_atomic_notify(GEN.as_ptr().cast(), u32::MAX) };
        crate::worker::work();
        while DONE.load(Ordering::Acquire) < n {
            core::hint::spin_loop();
        }
    }
}
