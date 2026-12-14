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
//! The shared state of the crew: the job in flight, the round, whether
//! the job is open, who is inside it, and how many threads sleep.

use super::crew_tally::Tally;
use super::crew_tune::Shape;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

/// How a thread sleeps while a word holds a value, and wakes the others.
/// A wait may return early; callers look at the word again.
pub trait Park: Sync {
    fn wait(&self, word: &AtomicU32, expected: u32);
    fn wake_all(&self, word: &AtomicU32);

    /// A count that only grows, in any unit, to time rounds by; 0 where
    /// the host has none, and then every worker takes every round.
    fn now(&self) -> u64 {
        0
    }
}

/// Polls before a thread parks. A decoding step posts a job every few
/// microseconds; a pool whose workers slept between jobs lost about a
/// seventh of each step on four threads to waking them (measured on the
/// bench host). A thread that polls this long first finds most jobs
/// awake, and still sleeps while the engine is idle.
const POLLS: u32 = 1 << 14;

/// `word` value once `done` holds for it, or its value after `POLLS`
/// polls, for the caller to park on.
#[inline]
pub(crate) fn settle(word: &AtomicU32, done: impl Fn(u32) -> bool) -> u32 {
    let mut v = word.load(Ordering::Acquire);
    for _ in 0..POLLS {
        if done(v) {
            break;
        }
        core::hint::spin_loop();
        v = word.load(Ordering::Acquire);
    }
    v
}

pub(super) type Task<'a> = dyn Fn(usize, &mut [f32]) + Sync + 'a;

/// The job being run: `data` cut into `count` chunks of `chunk`.
#[derive(Clone, Copy)]
pub(super) struct Job {
    pub(super) data: *mut f32,
    pub(super) len: usize,
    pub(super) chunk: usize,
    pub(super) count: usize,
    pub(super) task: *const Task<'static>,
}

pub struct Crew<P: Park> {
    pub(super) park: P,
    pub(super) hands: AtomicU32,
    pub(super) round: AtomicU32,
    pub(super) open: AtomicBool,
    pub(super) inside: AtomicU32,
    pub(super) next: AtomicUsize,
    pub(super) busy: AtomicBool,
    pub(super) asleep: AtomicU32,
    pub(super) job: UnsafeCell<Option<Job>>,
    pub(super) tally: Tally,
    pub(super) shape: Shape,
}

// SAFETY: `job` is written only by the poster while it is closed (`open`
// false) and no worker is inside; a worker counts itself inside before it
// looks at `open`, and reads the job only when it found it open, so the
// poster, which closes and waits for `inside` to reach 0, never writes it
// under a reader. Chunks are disjoint. The search of `shape` is reached
// only by the poster, which holds `busy`.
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
            open: AtomicBool::new(false),
            inside: AtomicU32::new(0),
            next: AtomicUsize::new(0),
            busy: AtomicBool::new(false),
            asleep: AtomicU32::new(0),
            job: UnsafeCell::new(None),
            tally: Tally::new(),
            shape: Shape::new(),
        }
    }

    /// Counts in a worker whose thread now runs, or soon will, `work`.
    /// A round ends when its chunks are taken and done, not when every
    /// hand has run.
    pub fn joined(&self) {
        self.hands.fetch_add(1, Ordering::AcqRel);
    }

    pub fn hands(&self) -> u32 {
        self.hands.load(Ordering::Acquire)
    }
}
