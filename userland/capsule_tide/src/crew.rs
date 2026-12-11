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
//! The workers of the engine: threads that wait for a job, take its chunks one
//! at a time with the thread that posted it, and say when they are done.
//! Nothing here makes a system call; the host supplies how a thread sleeps
//! on a word and wakes those sleeping on it (`Park`), so the proofs run the
//! same code on host threads.
//!
//! One job runs at a time. A worker takes part in every job: the poster
//! counts them all out and waits until each has finished touching it, so
//! the job borrowed closure and buffer outlive every use.

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use tide_engine::pool::Pool;

/// How a thread sleeps while a word holds a value, and wakes the others.
/// A wait may return early; callers look at the word again.
pub trait Park: Sync {
    fn wait(&self, word: &AtomicU32, expected: u32);
    fn wake_all(&self, word: &AtomicU32);
}

type Task<'a> = dyn Fn(usize, &mut [f32]) + Sync + 'a;

/// The job being run: `data` cut into `count` chunks of `chunk`.
#[derive(Clone, Copy)]
struct Job {
    data: *mut f32,
    len: usize,
    chunk: usize,
    count: usize,
    task: *const Task<'static>,
}

pub struct Crew<P: Park> {
    park: P,
    hands: AtomicU32,
    round: AtomicU32,
    left: AtomicU32,
    next: AtomicUsize,
    busy: AtomicBool,
    job: UnsafeCell<Option<Job>>,
}

// SAFETY: `job` is written only by the poster while no worker reads it (no
// round is open: `left` is 0) and read by workers only within the round it
// was published for, after the Acquire of `round` that the poster
// Release store made visible; chunks are disjoint, so no two threads hold
// the same element.
unsafe impl<P: Park> Sync for Crew<P> {}

// SAFETY: the pointers of the job are the only fields not Send, and they are
// meaningful only within a round, as for Sync above.
unsafe impl<P: Park + Send> Send for Crew<P> {}

impl<P: Park> Crew<P> {
    /// A crew with no workers yet; each joins with `joined`.
    pub const fn new(park: P) -> Self {
        Crew {
            park,
            hands: AtomicU32::new(0),
            round: AtomicU32::new(0),
            left: AtomicU32::new(0),
            next: AtomicUsize::new(0),
            busy: AtomicBool::new(false),
            job: UnsafeCell::new(None),
        }
    }

    /// Counts in a worker whose thread now runs, or soon will, `work`.
    /// Workers join before the first job: a round counts out every hand.
    pub fn joined(&self) {
        self.hands.fetch_add(1, Ordering::AcqRel);
    }

    pub fn hands(&self) -> u32 {
        self.hands.load(Ordering::Acquire)
    }

    /// The life of a worker: every round, its share of the chunks, then a count.
    pub fn work(&self) -> ! {
        let mut seen = 0;
        loop {
            let round = self.round.load(Ordering::Acquire);
            if round == seen {
                self.park.wait(&self.round, round);
                continue;
            }
            seen = round;
            // SAFETY: the round is open, so the job is published and stays
            // until the count of this worker below lets the poster go on.
            if let Some(job) = unsafe { *self.job.get() } {
                self.take_chunks(job);
            }
            if self.left.fetch_sub(1, Ordering::AcqRel) == 1 {
                self.park.wake_all(&self.left);
            }
        }
    }

    fn take_chunks(&self, job: Job) {
        loop {
            let i = self.next.fetch_add(1, Ordering::Relaxed);
            if i >= job.count {
                return;
            }
            let start = i * job.chunk;
            let n = job.chunk.min(job.len - start);
            // SAFETY: chunk i is handed to one thread only (`next`), lies
            // inside the buffer of the job, and the buffer outlives the round.
            let chunk = unsafe { core::slice::from_raw_parts_mut(job.data.add(start), n) };
            // SAFETY: the task outlives the round, as the buffer does.
            unsafe { (*job.task)(i, chunk) };
        }
    }
}

impl<P: Park> Pool for Crew<P> {
    fn chunks(&self, data: &mut [f32], chunk_len: usize, f: &Task<'_>) {
        let count = data.len().div_ceil(chunk_len.max(1));
        let hands = self.hands();
        if hands == 0 || count < 2 || self.busy.swap(true, Ordering::Acquire) {
            // No workers, nothing to share, or called from inside a job.
            return data.chunks_mut(chunk_len.max(1)).enumerate().for_each(|(i, c)| f(i, c));
        }
        // SAFETY: only the lifetime is erased; the round below ends, with
        // every worker counted out, before this call returns.
        let task: *const Task<'static> =
            unsafe { core::mem::transmute::<&Task<'_>, &'static Task<'static>>(f) };
        let job = Job { data: data.as_mut_ptr(), len: data.len(), chunk: chunk_len, count, task };
        // SAFETY: no round is open (`busy` was clear, and the last round
        // ended with `left` at 0), so no worker reads the job now.
        unsafe { *self.job.get() = Some(job) };
        self.next.store(0, Ordering::Relaxed);
        self.left.store(hands, Ordering::Relaxed);
        self.round.fetch_add(1, Ordering::Release);
        self.park.wake_all(&self.round);
        self.take_chunks(job);
        loop {
            let left = self.left.load(Ordering::Acquire);
            if left == 0 {
                break;
            }
            self.park.wait(&self.left, left);
        }
        // SAFETY: every worker is counted out of the round.
        unsafe { *self.job.get() = None };
        self.busy.store(false, Ordering::Release);
    }
}
