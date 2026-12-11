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

//! The guest's threads parked on a futex: woken by a reply, and forgotten.

use nonos_libc::mk_foreign_reply;

use super::super::futex_pick::{answers, pick, MATCH_ANY};
use super::super::handle::Guest;

impl Guest {
    /// Reply to at most `count` waiters on `uaddr` and report how many.
    /// The reply is the wake: each was left parked inside its own trap.
    pub fn wake(&mut self, uaddr: u64, count: u64) -> u64 {
        self.wake_bits(uaddr, count, MATCH_ANY)
    }

    /// `wake`, taking only waiters whose bitset meets `bits` (futex_pick).
    /// Each word a thread waits on is a waiter of its own and counts as one,
    /// as on Linux; the thread is answered once (futex_pick::answers) and
    /// leaves every word it was on. One whose reply fails has gone: it does
    /// not count, and what it would have used goes to the waiters after it.
    pub fn wake_bits(&mut self, uaddr: u64, count: u64, bits: u32) -> u64 {
        let mut woken = 0;
        while woken < count {
            let left = count - woken;
            let picked = pick(&self.waits, |t| self.futex_bits_of(t), uaddr, bits, left);
            let turn = answers(&self.waits, &picked);
            if turn.is_empty() {
                break;
            }
            for (tid, place, waiters) in turn {
                if mk_foreign_reply(tid, place) >= 0 {
                    woken += waiters;
                    self.rearm(tid);
                }
                self.forget_futex(tid);
            }
        }
        woken
    }

    /// The bitset `tid` waits with: MATCH_ANY unless WAIT_BITSET named one.
    pub fn futex_bits_of(&self, tid: u32) -> u32 {
        self.futex_bits.iter().find(|(t, _)| *t == tid).map_or(MATCH_ANY, |&(_, b)| b)
    }

    /// Take `tid` out of its futex wait, its timeout and its bitset.
    pub fn forget_futex(&mut self, tid: u32) {
        self.waits.retain(|&(w, _)| w != tid);
        self.futex_until.retain(|&(_, t)| t != tid);
        self.futex_bits.retain(|&(t, _)| t != tid);
    }

    /// Drop every wait `tid` is parked in, for a thread that is being ended:
    /// a wait left behind could later take what a live thread waits for.
    pub fn forget_waits(&mut self, tid: u32) {
        self.forget_futex(tid);
        self.blocked.retain(|w| w.tid != tid);
    }
}
