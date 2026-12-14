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
//! The side of the poster: publishing a job, taking chunks beside the
//! workers until none is left to take, and waiting until no worker is
//! still inside the job, so every chunk taken is done. A worker that has not woken for the round is not waited
//! for: on a busy machine a sleeping or descheduled worker would otherwise
//! hold up every round.

use super::crew_state::{Crew, Job, Park, Task};
use super::crew_tally::Tally;
use super::Pool;
use core::sync::atomic::Ordering;

impl<P: Park> Pool for Crew<P> {
    fn chunks(&self, data: &mut [f32], chunk_len: usize, f: &Task<'_>) {
        let count = data.len().div_ceil(chunk_len.max(1));
        if self.hands() == 0 || count < 2 || self.busy.swap(true, Ordering::Acquire) {
            // No workers, nothing to share, or called from inside a job.
            return data.chunks_mut(chunk_len.max(1)).enumerate().for_each(|(i, c)| f(i, c));
        }
        let (width, began) = self.shape();
        if width == 0 {
            data.chunks_mut(chunk_len.max(1)).enumerate().for_each(|(i, c)| f(i, c));
            Tally::add(&self.tally.rounds, 1);
            Tally::add(&self.tally.chunks, count as u64);
            Tally::add(&self.tally.own, count as u64);
            self.shaped(began);
            return self.busy.store(false, Ordering::Release);
        }
        // SAFETY: only the lifetime is erased; the job is closed, with no
        // worker inside it, before this call returns.
        let task: *const Task<'static> =
            unsafe { core::mem::transmute::<&Task<'_>, &'static Task<'static>>(f) };
        let job = Job { data: data.as_mut_ptr(), len: data.len(), chunk: chunk_len, count, task };
        // SAFETY: the job is closed and no worker is inside it (the last
        // call waited for both), so no thread reads the job now.
        unsafe { *self.job.get() = Some(job) };
        self.next.store(0, Ordering::Relaxed);
        self.open.store(true, Ordering::SeqCst);
        self.round.fetch_add(1, Ordering::Release);
        self.rouse(&self.round);
        let own = self.take_chunks(job);
        let t = &self.tally;
        Tally::add(&t.rounds, 1);
        Tally::add(&t.chunks, count as u64);
        Tally::add(&t.own, own as u64);
        // A worker counts itself inside before it looks at `open`; once
        // closed, a worker that looks finds it closed and leaves the job be.
        self.open.store(false, Ordering::SeqCst);
        if self.inside.load(Ordering::SeqCst) != 0 {
            Tally::add(&t.waited, 1);
            self.wait_for(&self.inside, |v| v == 0);
        }
        // SAFETY: the job is closed and no worker is inside it.
        unsafe { *self.job.get() = None };
        self.shaped(began);
        self.busy.store(false, Ordering::Release);
    }
}
