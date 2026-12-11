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

//! Linux futex queue, written out from kernel/futex/waitwake.c and
//! requeue.c, for the futex_calls fuzz target to hold the personality
//! waiters to: oldest first, each on one word with its bitset and the
//! deadline it asked for. A wake takes the oldest whose bitset meets its
//! own, up to its count; a requeue wakes then moves; a deadline passes
//! once the clock reaches it. A thread the kernel no longer has (gone) is
//! dropped where a wake meets it and is not counted, as the shipped wake
//! counts only a reply that reached its thread.

use alloc::vec::Vec;

use crate::linux::guest::futex_pick::MATCH_ANY;
use crate::linux::guest::Guest;

#[derive(Clone, Copy, Debug)]
pub struct Waiter {
    pub tid: u32,
    pub word: u64,
    pub bits: u32,
    /// The monotonic millisecond the timeout falls due: the asked time,
    /// in nanoseconds, rounded up.
    pub due: Option<u128>,
}

#[derive(Default)]
pub struct Queue {
    pub waiters: Vec<Waiter>,
    pub gone: Vec<u32>,
}

impl Queue {
    /// Take the waiter at `at`; its thread, if it is there to answer.
    fn take(&mut self, at: usize) -> Option<u32> {
        let w = self.waiters.remove(at);
        (!self.gone.contains(&w.tid)).then_some(w.tid)
    }

    /// futex_wake: the threads answered, at most `count`.
    pub fn wake(&mut self, word: u64, bits: u32, count: u64) -> Vec<u32> {
        let mut woken = Vec::new();
        let mut at = 0;
        while at < self.waiters.len() && (woken.len() as u64) < count {
            let w = self.waiters[at];
            if w.word != word || w.bits & bits == 0 {
                at += 1;
                continue;
            }
            woken.extend(self.take(at));
        }
        woken
    }

    /// futex_requeue: `nr_wake` woken on `from`, bitsets aside, then the
    /// next `nr_requeue` there moved to `to`; the woken, and how many moved.
    pub fn requeue(
        &mut self,
        from: u64,
        to: u64,
        nr_wake: u64,
        nr_requeue: u64,
    ) -> (Vec<u32>, u64) {
        let woken = self.wake(from, MATCH_ANY, nr_wake);
        let mut moved = 0;
        for w in self.waiters.iter_mut().filter(|w| w.word == from) {
            if moved == nr_requeue {
                break;
            }
            w.word = to;
            moved += 1;
        }
        (woken, moved)
    }

    /// Every wait due by `now`: the threads answered ETIMEDOUT.
    pub fn expire(&mut self, now: u64) -> Vec<u32> {
        let mut out = Vec::new();
        while let Some(at) =
            self.waiters.iter().position(|w| w.due.is_some_and(|d| d <= now.into()))
        {
            out.extend(self.take(at));
        }
        out
    }

    /// The guest waiters, bitsets and deadlines are those of this queue, and
    /// nothing is kept for a thread that is not waiting.
    pub fn same(&self, g: &Guest) -> bool {
        let waits = self.waiters.iter().map(|w| (w.tid, w.word));
        let bits = self.waiters.iter().all(|w| g.futex_bits_of(w.tid) == w.bits);
        let named = self.waiters.iter().filter(|w| w.bits != MATCH_ANY).count();
        let timed = self.waiters.iter().filter(|w| w.due.is_some());
        let due = |w: &Waiter| {
            let set: Vec<u64> =
                g.futex_until.iter().filter(|u| u.1 == w.tid).map(|u| u.0).collect();
            set.len() == 1 && w.due.is_some_and(|d| d >= 1 << 62 || u128::from(set[0]) == d)
        };
        let timed_ok = timed.clone().all(due) && g.futex_until.len() == timed.count();
        g.waits.iter().copied().eq(waits) && bits && g.futex_bits.len() == named && timed_ok
    }
}
