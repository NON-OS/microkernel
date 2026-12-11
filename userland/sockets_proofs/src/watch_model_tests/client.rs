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

//! What a client does with the table: harvest a doorbell, which may be lost
//! on the way, ARM it, and the drain at the end that must leave nothing owed.

use super::sim::Sim;
use super::{waiter_of, WAITERS};
use crate::watch::table::Armed;

impl Sim {
    /// Hands what `out[..n]` carries to the client, each bit checked as owed.
    fn deliver(&mut self, n: usize) {
        let seed = self.seed;
        for r in &self.out[..n] {
            let h = (r.token - 0xABCD_0000) as u32;
            let e = self.model.get_mut(&h).expect("told about a socket nobody watches");
            assert_eq!(
                r.bits & !e.owed,
                0,
                "seed {seed}: told {:#x}, owed only {:#x}",
                r.bits,
                e.owed
            );
            e.owed &= !r.bits;
        }
    }

    pub(super) fn harvest(&mut self) {
        let seed = self.seed;
        let tid = WAITERS[self.rng.below(2) as usize];
        let max = 1 + self.rng.below(4) as usize;
        match self.w.harvest(tid, max, &mut self.out) {
            Some((seq, n, _)) => {
                assert!(!self.outstanding.contains_key(&tid), "seed {seed}: two outstanding");
                let lost = self.rng.below(4) == 0;
                self.outstanding.insert(tid, (seq, !lost));
                if !lost {
                    self.deliver(n);
                }
            }
            None => {
                let owed = self.model.iter().any(|(h, e)| waiter_of(*h) == tid && e.owed != 0);
                assert!(
                    self.outstanding.contains_key(&tid) || !owed,
                    "seed {seed}: owed but not handed"
                );
            }
        }
    }

    pub(super) fn arm(&mut self) {
        let seed = self.seed;
        let tid = WAITERS[self.rng.below(2) as usize];
        if let Some((seq, got)) = self.outstanding.remove(&tid) {
            // A client that lost its doorbell does not know its seq.
            let named = if got { seq } else { 0 };
            let want = if got { Armed::Acked } else { Armed::Resent };
            assert_eq!(self.w.arm(tid, named), want, "seed {seed}: arm");
            let (n, _) = self.w.take(tid, 16, &mut self.out);
            self.deliver(n);
        }
    }

    /// Drain: everything still owed reaches its waiter.
    pub(super) fn drain(mut self) {
        let seed = self.seed;
        for tid in WAITERS {
            if let Some((seq, got)) = self.outstanding.remove(&tid) {
                let _ = self.w.arm(tid, if got { seq } else { 0 });
            }
            loop {
                let (n, more) = self.w.take(tid, 16, &mut self.out);
                self.deliver(n);
                if !more {
                    break;
                }
            }
        }
        for (h, e) in &self.model {
            assert_eq!(e.owed, 0, "seed {seed}: socket {h} still owed {:#x}", e.owed);
        }
    }
}
