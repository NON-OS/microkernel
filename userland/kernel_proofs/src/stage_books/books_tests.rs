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

//! Guards no order of the release paths reaches alone, each asked directly:
//! a unit recorded only by its owner and only once, a release settled only
//! for an entry made `Freed`, a run attached only to a `Live` entry, a ticket
//! of an entry gone never acting on the next one in its slot, and the idle
//! line at most once a second with no entry taken.

use super::host::{pages, Host, HostPromise};
use super::stage::account::StageAccount;
use super::stage::entry::{Release, State, Worker};
use super::stage::flow::{finish, orphan, step_dying};
use super::stage::flow_call::{claim, keep_record, pace};
use super::stage::flow_take::take;
use super::stage::work::Slot;
use super::stage::work::{Begin, End, Pick};
use super::stage_bounds::Class;
use crate::memory::phys::allocator::FreeReport;

fn dying_run(h: &mut Host, n: usize) {
    let a = StageAccount::open().expect("a token");
    let t = take(h, 1, &a, (Class::Spawn, pages(n))).expect("room");
    assert!(pace(h, &t).is_ok());
    assert!(claim(h, &t, 1 << 20, 0).is_ok());
    orphan(h, 1);
}

#[test]
fn a_unit_is_recorded_by_its_owner_alone_and_once() {
    let mut h = Host::new();
    dying_run(&mut h, 48);
    let Begin::Unit(u) = h.books.begin(Worker::Cpu(1), Pick::AnyDying) else { panic!("a unit") };
    assert_eq!(h.books.end(Worker::Cpu(2), &u), End::Refused, "recorded by another CPU");
    assert_eq!(h.books.end(Worker::Call(1), &u), End::Refused, "recorded by a thread");
    assert_eq!(h.books.end(Worker::Cpu(1), &u), End::More);
    let Begin::Unit(next) = h.books.begin(Worker::Cpu(1), Pick::AnyDying) else { panic!("a unit") };
    assert_eq!(h.books.end(Worker::Cpu(1), &u), End::Refused, "a unit recorded twice");
    let e = h.books.slots.iter().flatten().next().expect("the entry");
    assert_eq!((e.zeroed, e.owner), (16, Some(Worker::Cpu(1))));
    assert_eq!(next.from, 16);
}

#[test]
fn a_release_settles_only_an_entry_made_freed() {
    let mut h = Host::new();
    dying_run(&mut h, 16);
    let slot = Slot::of(0).expect("slot 0");
    let forged = Release { slot, serial: 1, run: None };
    assert_eq!(h.books.settle(&forged, FreeReport::Freed).0.map(|e| e.serial), None);
    assert_eq!((h.books.entries(), h.books.class_entries), (1, [0, 1, 0]));
    step_dying(&mut h, 0);
    assert_eq!((h.books.entries(), h.freed()), (0, 1));
}

#[test]
fn a_ticket_of_an_entry_gone_never_acts_on_the_next_in_its_slot() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let old = take(&mut h, 1, &a, (Class::Spawn, pages(16))).expect("room");
    orphan(&mut h, 1);
    step_dying(&mut h, 0);
    let new = take(&mut h, 1, &a, (Class::Spawn, pages(16))).expect("room");
    assert!(keep_record(&mut h, &old, vec![1; 8]).is_err());
    assert!(h.books.charge(&old, 1 << 20).is_none());
    finish(&mut h, old);
    let e = h.books.slots.iter().flatten().next().expect("the new entry");
    let records = e.records.iter().flatten().count();
    assert_eq!((e.state, records, e.charged), (State::Live, 0, None));
    finish(&mut h, new);
}

#[test]
fn the_idle_line_waits_for_a_new_second_and_for_no_entry_taken() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    for _ in 0..2 {
        let t = take(&mut h, 1, &a, (Class::Open, pages(16))).expect("room");
        finish(&mut h, t);
        step_dying(&mut h, 0);
    }
    assert_eq!(h.lines.len(), 1, "two idle lines in one second");
    let t = take(&mut h, 1, &a, (Class::Open, pages(16))).expect("room");
    h.now += 1;
    step_dying(&mut h, 0);
    assert_eq!(h.lines.len(), 1, "an idle line while an entry is held");
    finish(&mut h, t);
    step_dying(&mut h, 0);
    assert_eq!(h.lines, vec!["[STAGE] idle free=1000 low=900 entries=0 lost=0"; 2]);
}

#[test]
fn an_entry_is_charged_for_one_run_alone() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 1, &a, (Class::Spawn, pages(1))).expect("room");
    assert!(h.books.charge(&t, 1 << 20).is_none(), "charged with no promise");
    drop(h.books.keep_promise(&t, HostPromise::new(&h.promised, pages(1))));
    assert!(h.books.charge(&t, 1 << 20).is_some());
    assert!(h.books.charge(&t, 1 << 20).is_none(), "a second run charged to one entry");
    assert_eq!((h.books.class_frames, a.charge().frames), ([0, 1, 0], [0, 1, 0]));
    finish(&mut h, t);
}
