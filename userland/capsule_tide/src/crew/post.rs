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
//! The side of the poster: publishing a job, taking chunks beside the workers,
//! and waiting until every worker has counted out of the round.

use super::state::{Crew, Job, Park, Task};
use core::sync::atomic::Ordering;
use tide_engine::pool::Pool;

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
