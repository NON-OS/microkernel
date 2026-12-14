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
//! The side of a worker: waiting for a round, stepping inside the job
//! while it is open, and taking chunks until none is left.

use super::crew_state::{settle, Crew, Job, Park};
use core::sync::atomic::Ordering;

impl<P: Park> Crew<P> {
    /// The life of a worker: every round, its share of the chunks if the
    /// job is still open when it wakes.
    pub fn work(&self) -> ! {
        let (mut seen, seat) = (0, self.seat());
        loop {
            let round = settle(&self.round, |r| r != seen);
            if round == seen {
                self.nap(&self.round, round);
                continue;
            }
            seen = round;
            if self.outside(seat) {
                continue;
            }
            self.inside.fetch_add(1, Ordering::SeqCst);
            if self.open.load(Ordering::SeqCst) {
                // SAFETY: the job is open and this worker is inside it, so
                // the poster keeps it until this worker steps out below.
                if let Some(job) = unsafe { *self.job.get() } {
                    self.take_chunks(job);
                }
            }
            if self.inside.fetch_sub(1, Ordering::SeqCst) == 1 && !self.open.load(Ordering::SeqCst)
            {
                self.rouse(&self.inside);
            }
        }
    }

    /// Runs chunks until none is left; how many it ran.
    pub(super) fn take_chunks(&self, job: Job) -> usize {
        let mut ran = 0;
        loop {
            let i = self.next.fetch_add(1, Ordering::Relaxed);
            if i >= job.count {
                return ran;
            }
            ran += 1;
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
