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

//! The steps of model.rs on the books, and the walk over every order of
//! them: each order is run again from a fresh world, to its end, then the
//! later ticks drain what is left and the books must read 0, with the run
//! freed once and never written after.

use super::model::{Phase, World};
use super::stage::entry::Worker;
use super::stage::flow::step_dying;
use super::stage::hands::Hands;
use super::stage::work::{Begin, End, Pick};
use crate::memory::phys::allocator::FreeReport;

impl World {
    pub(super) fn work(&mut self, phase: Phase, worker: Worker, pick: Pick) -> Phase {
        let host = &mut self.host;
        match phase {
            Phase::Unload => {
                drop(host.books.unload(&self.ticket));
                Phase::Begin
            }
            Phase::Begin => match host.books.begin(worker, pick) {
                Begin::Nothing => Phase::Done,
                Begin::Unit(u) => Phase::End(u),
                Begin::Free(r) => Phase::Settle(r),
            },
            Phase::End(u) => {
                Hands::zero(host, u.start, u.from, u.pages);
                self.worked = self.worked || matches!(worker, Worker::Call(_));
                match host.books.end(worker, &u) {
                    End::Free(r) => Phase::Settle(r),
                    End::More => Phase::Begin,
                    End::Refused => Phase::Done,
                }
            }
            Phase::Settle(r) => {
                let report = match r.run {
                    Some((start, pages)) => Hands::free(host, start, pages),
                    None => FreeReport::Freed,
                };
                drop(host.books.settle(&r, report));
                Phase::Done
            }
            Phase::Done => Phase::Done,
        }
    }
}

/// Every order of the steps of the world `make` builds, each run to its end
/// and drained; the number of orders.
pub(super) fn explore(make: &dyn Fn() -> World) -> usize {
    walk(make, &mut Vec::new())
}

fn walk(make: &dyn Fn() -> World, order: &mut Vec<usize>) -> usize {
    let mut w = make();
    for &a in order.iter() {
        w.step(a);
    }
    let acts = w.enabled();
    if acts.is_empty() {
        drained(w);
        return 1;
    }
    let mut orders = 0;
    for a in acts {
        order.push(a);
        orders += walk(make, order);
        order.pop();
    }
    orders
}

/// What the later ticks leave: the books and the account at 0, no gate held,
/// and every run freed once.
pub(super) fn drained(mut w: World) {
    for _ in 0..1_000 {
        if w.host.books.entries() == 0 {
            break;
        }
        step_dying(&mut w.host, 99);
    }
    let b = &w.host.books;
    assert_eq!(b.entries(), 0, "an entry left");
    assert_eq!((b.class_entries, b.class_frames, b.gate), ([0; 3], [0; 3], [None; 3]));
    let c = w.account.charge();
    assert_eq!((c.entries, c.frames), ([0; 3], [0; 3]), "a charge left");
    assert_eq!(w.host.freed(), w.host.runs.len(), "a run not freed once");
    assert_eq!(w.host.promised.get(), 0, "a promise not given back");
}
