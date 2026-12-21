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

//! One entry worked on by a thread in `finish`, its `orphan` and the drains
//! of several CPUs, one hold of the books per step, as the kernel interleaves
//! them. A zero lands just before the hold that records it and a free just
//! before the one that settles it, where another CPU could act between.

use std::sync::Arc;

use super::host::{pages, Host};
use super::stage::account::StageAccount;
use super::stage::entry::{Release, Ticket, Worker};
use super::stage::flow_call::claim;
use super::stage::flow_take::take;
use super::stage::work::{Pick, Slot, Unit};
use super::stage_bounds::Class;

pub(super) const PID: u32 = 7;

#[derive(Clone, Copy)]
pub(super) enum Phase {
    Unload,
    Begin,
    End(Unit),
    Settle(Release),
    Done,
}

pub(super) struct World {
    pub host: Host,
    pub account: Arc<StageAccount>,
    pub ticket: Ticket,
    pub mine: Pick,
    pub finisher: Phase,
    pub worked: bool,
    pub orphaned: bool,
    pub drains: Vec<(Phase, u32)>,
}

impl World {
    /// An entry of `pages` frames, records kept and run claimed; `finisher`
    /// says whether its thread is still in the call, else it is `Dying`.
    pub fn new(n: usize, finisher: bool, drains: usize, begins: u32) -> World {
        let mut host = Host::new();
        let account = StageAccount::open().expect("a token");
        let ticket = take(&mut host, PID, &account, (Class::Spawn, pages(n))).expect("room");
        assert!(host.books.keep_record(&ticket, vec![1; 64]).is_ok());
        assert!(claim(&mut host, &ticket, 1 << 20, 0).is_ok());
        let slot = host.books.slots.iter().position(Option::is_some).expect("the entry");
        let serial = host.books.slots[slot].as_ref().expect("the entry").serial;
        if !finisher {
            drop(host.books.make_dying(PID));
        }
        let fin = if finisher { Phase::Unload } else { Phase::Done };
        let drains = vec![(Phase::Begin, begins); drains];
        let mine = Pick::Mine(Slot::of(slot).expect("a slot"), serial);
        World {
            host,
            account,
            ticket,
            mine,
            finisher: fin,
            worked: false,
            orphaned: !finisher,
            drains,
        }
    }

    /// Steps that can run now: 0 the thread, 1 its death at a pause, 2 its
    /// orphan, which comes only once no CPU runs it (finalize.rs), then one
    /// per drain.
    pub fn enabled(&self) -> Vec<usize> {
        let mut acts = Vec::new();
        if !matches!(self.finisher, Phase::Done) {
            acts.push(0);
        }
        let paused = matches!(self.finisher, Phase::Begin) && self.worked;
        if paused {
            acts.push(1);
        }
        if !self.orphaned && (paused || matches!(self.finisher, Phase::Unload | Phase::Done)) {
            acts.push(2);
        }
        for (i, (phase, left)) in self.drains.iter().enumerate() {
            if !matches!(phase, Phase::Begin) || *left > 0 {
                acts.push(3 + i);
            }
        }
        acts
    }

    pub fn step(&mut self, act: usize) {
        match act {
            0 => self.finisher = self.work(self.finisher, Worker::Call(PID), self.mine),
            1 => self.finisher = Phase::Done,
            2 => {
                drop(self.host.books.make_dying(PID));
                self.orphaned = true;
                self.finisher = Phase::Done;
            }
            n => {
                let (phase, left) = self.drains[n - 3];
                let next =
                    self.work(phase, Worker::Cpu(u32::try_from(n).expect("a CPU")), Pick::AnyDying);
                let left = if matches!(phase, Phase::Begin) { left - 1 } else { left };
                self.drains[n - 3] =
                    (if matches!(next, Phase::Done) { Phase::Begin } else { next }, left);
            }
        }
    }
}
