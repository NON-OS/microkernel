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

//! The table and the reference side by side, and what the transports do to
//! a socket: watch, unwatch, rearm on EAGAIN, and a change of level.

use std::collections::HashMap;

use super::{token_of, waiter_of, Expect, Rng, Watches};
use crate::sockets::SocketKey;
use crate::watch::table::{Ready, ERR, HUP, READ, WRITE};

/// The table, the reference, and the doorbell out per waiter with whether
/// the client got it.
pub(super) struct Sim {
    pub(super) seed: u64,
    pub(super) rng: Rng,
    pub(super) w: Watches,
    pub(super) model: HashMap<u32, Expect>,
    pub(super) outstanding: HashMap<u32, (u64, bool)>,
    pub(super) out: [Ready; 16],
}

impl Sim {
    pub(super) fn new(seed: u64) -> Self {
        Sim {
            seed,
            rng: Rng(seed | 1),
            w: Watches::new(),
            model: HashMap::new(),
            outstanding: HashMap::new(),
            out: [Ready { token: 0, bits: 0 }; 16],
        }
    }

    pub(super) fn watch(&mut self, h: u32, k: SocketKey) {
        let interest = [READ, WRITE, READ | WRITE][self.rng.below(3) as usize];
        let level = (self.rng.below(16)) as u8;
        assert_eq!(self.w.watch(k, interest, token_of(h), waiter_of(h), level), Ok(level));
        self.model.insert(
            h,
            Expect {
                interest,
                armed: interest & !level,
                owed: 0,
                hup_told: level & (HUP | ERR) != 0,
            },
        );
    }

    pub(super) fn unwatch(&mut self, h: u32, k: SocketKey) {
        self.w.unwatch(k);
        self.model.remove(&h);
        // A waiter left watching nothing is forgotten, its doorbell
        // with it: its ARM is stale from here on.
        let tid = waiter_of(h);
        if !self.model.keys().any(|x| waiter_of(*x) == tid) {
            self.outstanding.remove(&tid);
        }
    }

    pub(super) fn rearm(&mut self, h: u32, k: SocketKey) {
        let dir = [READ, WRITE][self.rng.below(2) as usize];
        self.w.rearm(k, dir);
        if let Some(e) = self.model.get_mut(&h) {
            e.armed |= dir & e.interest;
        }
    }

    pub(super) fn observe(&mut self, h: u32, k: SocketKey) {
        let seed = self.seed;
        let level = self.rng.below(16) as u8;
        let due = self.w.observe(k, level);
        if let Some(e) = self.model.get_mut(&h) {
            let mut fire = e.armed & level;
            if level & (HUP | ERR) != 0 && !e.hup_told {
                fire |= level & (HUP | ERR);
                e.hup_told = true;
            }
            e.armed &= !fire;
            e.owed |= fire;
            let tid = waiter_of(h);
            assert_eq!(
                due,
                (fire != 0 && !self.outstanding.contains_key(&tid)).then_some(tid),
                "seed {seed}: doorbell due"
            );
        } else {
            assert_eq!(due, None);
        }
    }
}
