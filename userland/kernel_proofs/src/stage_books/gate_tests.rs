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

//! Condition 10 of the second review: at most one run search per class at a
//! time, through the gate of its class under the lock of the books. A call
//! that finds the gate taken asks `GATE_TRIES` times with a pause between,
//! then is EAGAIN; a crowd of one class never holds the gate of another, and
//! a holder that dies or returns lets its gate go.

use super::host::{pages, Host};
use super::stage::account::StageAccount;
use super::stage::flow::{finish, orphan};
use super::stage::flow_call::{claim, pace};
use super::stage::flow_take::take;
use super::stage_bounds::{Class, GATE_TRIES};
use crate::syscall::microkernel::errnos::{ERRNO_AGAIN, ERRNO_NOMEM};

#[test]
fn a_second_search_of_a_class_waits_its_tries_then_is_eagain() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let first = take(&mut h, 1, &a, (Class::Spawn, pages(16))).expect("room");
    let second = take(&mut h, 2, &a, (Class::Spawn, pages(16))).expect("room");
    assert!(pace(&mut h, &first).is_ok());
    assert_eq!(pace(&mut h, &second), Err(ERRNO_AGAIN));
    assert_eq!(h.pauses, GATE_TRIES as usize - 1);
    for class in [Class::Broker, Class::Open] {
        let other = take(&mut h, 3, &a, (class, pages(16))).expect("room");
        assert!(pace(&mut h, &other).is_ok(), "{class:?} held by a spawn search");
        finish(&mut h, other);
    }
    assert!(claim(&mut h, &first, 1 << 20, 0).is_ok());
    assert!(pace(&mut h, &second).is_ok(), "the gate let go by the claim");
    finish(&mut h, first);
    finish(&mut h, second);
}

#[test]
fn a_refused_claim_lets_the_gate_go_and_gives_the_charge_back() {
    let mut h = Host::new();
    h.refuse_claims = true;
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 1, &a, (Class::Broker, pages(16))).expect("room");
    assert!(pace(&mut h, &t).is_ok());
    assert_eq!(claim(&mut h, &t, 1 << 20, 0), Err(ERRNO_NOMEM));
    assert_eq!(
        (h.books.gate, a.charge().frames, h.books.class_frames),
        ([None; 3], [0; 3], [0; 3])
    );
    assert_eq!(h.promised.get(), 0, "the promise kept past a refused claim");
    assert!(h.books.charge(&t, 1 << 20).is_none(), "a charge with no promise");
    finish(&mut h, t);
    assert!(h.runs.is_empty() && a.charge().frames == [0; 3]);
}

#[test]
fn a_holder_that_dies_or_returns_lets_its_gate_go() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let dying = take(&mut h, 1, &a, (Class::Open, pages(16))).expect("room");
    assert!(pace(&mut h, &dying).is_ok());
    orphan(&mut h, 1);
    assert_eq!(h.books.gate, [None; 3]);
    let back = take(&mut h, 2, &a, (Class::Open, pages(16))).expect("room");
    assert!(pace(&mut h, &back).is_ok());
    finish(&mut h, back);
    assert_eq!(h.books.gate, [None; 3]);
    let _ = dying;
}

#[test]
fn a_dying_entry_neither_takes_the_gate_nor_charges_nor_claims() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 1, &a, (Class::Spawn, pages(16))).expect("room");
    orphan(&mut h, 1);
    assert_eq!(pace(&mut h, &t), Err(ERRNO_AGAIN));
    assert_eq!(claim(&mut h, &t, 1 << 20, 0), Err(ERRNO_NOMEM));
    assert!(h.runs.is_empty() && a.charge().frames == [0; 3]);
    assert_eq!(a.charge().pace, [(0, 0); 3], "a dying entry counted in the rate");
}
