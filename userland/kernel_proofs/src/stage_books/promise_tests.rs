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
//! Items 2 and 3 of the alloc page, after minor 2 of the hostile review: no
//! take and no wait at the gate holds a promise; the claim of step 8 makes
//! it, with no pause between it and the claim, takes its run from it and
//! gives it back on every path, once. A promise refused, or an entry no
//! longer `Live`, claims nothing and gives the charge back.

use std::cell::Cell;
use std::rc::Rc;

use super::host::{pages, Host, HostPromise};
use super::stage::account::StageAccount;
use super::stage::flow::{finish, orphan};
use super::stage::flow_call::{claim, pace};
use super::stage::flow_take::take;
use super::stage_bounds::Class;
use crate::syscall::microkernel::errnos::ERRNO_NOMEM;

#[test]
fn no_take_or_wait_at_the_gate_promises_and_the_claim_promises_with_no_pause() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 1, &a, (Class::Spawn, pages(40))).expect("room");
    let _other = take(&mut h, 2, &a, (Class::Broker, pages(16))).expect("room");
    assert_eq!(h.promised.get(), 0, "a take promised");
    assert!(pace(&mut h, &t).is_ok());
    assert_eq!(h.promised.get(), 0, "the gate promised");
    let (seen, promised) = (Rc::new(Cell::new(0)), Rc::clone(&h.promised));
    let at_claim = Rc::clone(&seen);
    h.at_claim = Some(Box::new(move |_| at_claim.set(promised.get())));
    let pauses = h.pauses;
    assert!(claim(&mut h, &t, 1 << 20, 0).is_ok());
    assert_eq!((seen.get(), h.promised.get(), h.pauses), (40, 0, pauses));
    finish(&mut h, t);
}

#[test]
fn a_claim_refused_its_promise_gives_the_charge_and_the_gate_back() {
    let mut h = Host::new();
    h.refuse_promises = true;
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 1, &a, (Class::Open, pages(8))).expect("room");
    assert!(pace(&mut h, &t).is_ok());
    assert_eq!(claim(&mut h, &t, 1 << 20, 0), Err(ERRNO_NOMEM));
    let counts = (h.books.gate, h.books.class_frames, a.charge().frames);
    assert_eq!(counts, ([None; 3], [0; 3], [0; 3]));
    assert!(h.runs.is_empty());
    finish(&mut h, t);
    assert_eq!(h.books.entries(), 0);
}

#[test]
fn the_claim_takes_its_run_from_the_promise_and_gives_the_promise_back() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 1, &a, (Class::Spawn, pages(40))).expect("room");
    assert!(pace(&mut h, &t).is_ok());
    assert!(claim(&mut h, &t, 1 << 20, 0).is_ok());
    assert_eq!(h.promised.get(), 0, "the frames counted twice past the claim");
    let e = h.books.slots.iter().flatten().next().expect("the entry");
    assert!(e.promise.is_none() && e.run.is_some());
    finish(&mut h, t);
}

#[test]
fn a_claim_of_an_entry_no_longer_live_promises_nothing() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 1, &a, (Class::Spawn, pages(40))).expect("room");
    assert!(pace(&mut h, &t).is_ok());
    orphan(&mut h, 1);
    assert_eq!(claim(&mut h, &t, 1 << 20, 0), Err(ERRNO_NOMEM));
    assert_eq!((h.promised.get(), h.runs.len(), a.charge().frames), (0, 0, [0; 3]));
}

#[test]
fn a_promise_is_kept_only_by_a_live_entry() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 1, &a, (Class::Open, pages(8))).expect("room");
    orphan(&mut h, 1);
    let late = HostPromise::new(&h.promised, pages(4));
    assert!(h.books.keep_promise(&t, late).is_some(), "a dying entry took a promise");
    assert_eq!(h.promised.get(), 0);
}
