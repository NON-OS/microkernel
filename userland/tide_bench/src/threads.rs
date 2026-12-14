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
//! The Pool of the engine on the host: the crew NONOS capsule runs
//! (`tide_engine::pool::Crew`), its workers started once and sleeping on a
//! condition variable where the sleep of the capsule on the futex of the kernel, so
//! the bench times the pool the capsule has.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Instant;
use tide_engine::pool::{Crew, Park, Pool};

/// A sleep on a word, for every word the crew has: a waiter checks the
/// word under the lock and the waker takes the lock before it wakes, so a
/// change made before a wake is never missed.
#[derive(Default)]
pub struct Sleep {
    lock: Mutex<()>,
    bell: Condvar,
}

impl Park for Sleep {
    fn wait(&self, word: &AtomicU32, expected: u32) {
        let mut held = self.lock.lock().unwrap_or_else(|p| p.into_inner());
        while word.load(Ordering::Acquire) == expected {
            held = self.bell.wait(held).unwrap_or_else(|p| p.into_inner());
        }
    }

    fn wake_all(&self, _: &AtomicU32) {
        let held = self.lock.lock().unwrap_or_else(|p| p.into_inner());
        self.bell.notify_all();
        drop(held);
    }

    /// Nanoseconds since the first reading, plus one: never 0.
    fn now(&self) -> u64 {
        static START: OnceLock<Instant> = OnceLock::new();
        START.get_or_init(Instant::now).elapsed().as_nanos() as u64 + 1
    }
}

pub struct Threads {
    crew: Arc<Crew<Sleep>>,
    count: usize,
}

impl Threads {
    /// A pool of `n` threads: this one and `n - 1` workers.
    pub fn new(n: usize) -> Result<Threads, String> {
        let crew = Arc::new(Crew::new(Sleep::default()));
        for i in 1..n.max(1) {
            let c = Arc::clone(&crew);
            std::thread::Builder::new()
                .name(format!("tide-{i}"))
                .spawn(move || c.work())
                .map_err(|e| format!("worker {i}: {e}"))?;
            crew.joined();
        }
        Ok(Threads { crew, count: n.max(1) })
    }

    /// The threads the pool runs on, this one included.
    pub fn count(&self) -> usize {
        self.count
    }
}

impl Pool for Threads {
    fn chunks(&self, data: &mut [f32], chunk_len: usize, f: &(dyn Fn(usize, &mut [f32]) + Sync)) {
        self.crew.chunks(data, chunk_len, f)
    }
}
