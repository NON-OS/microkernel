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
//! The claim of step 8 and the drain (ADR 0004, books page): the call owns
//! its entry from the charge to the record of the run; a call killed in
//! between, the search of its claim included, never returns, and its entry
//! and charge go back by the drain; a unit the books cannot zero withholds
//! its run, counted lost, never freed unzeroed.

use super::host::{pages, Host, HostPromise};
use super::stage::account::StageAccount;
use super::stage::flow::{finish, orphan, step_dying};
use super::stage::flow_call::{claim, pace};
use super::stage::flow_take::take;
use super::stage_bounds::Class;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// The call owns its entry from the charge to the record of its run, so no
/// drain frees it while the call runs; the record is made by that call once.
#[test]
fn a_run_is_attached_only_by_the_call_that_owns_its_entry() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 1, &a, (Class::Broker, pages(16))).expect("room");
    assert!(h.books.attach(&t, 0x1000).is_none(), "attached with no charge");
    drop(h.books.keep_promise(&t, HostPromise::new(&h.promised, pages(16))));
    assert!(h.books.charge(&t, 1 << 20).is_some());
    assert!(h.books.charge(&t, 1 << 20).is_none(), "charged twice");
    step_dying(&mut h, 0);
    assert_eq!(h.books.entries(), 1, "the drain took a live entry");
    assert!(matches!(h.books.attach(&t, 0x1000), Some((true, Some(_)))));
    assert!(h.books.attach(&t, 0x2000).is_none(), "attached twice");
    assert_eq!(h.books.slots.iter().flatten().next().expect("the entry").run, Some(0x1000));
}

/// The major of the re-review: a call killed after its charge never comes
/// back to record a run or give the charge back; `orphan` ends its ownership
/// and the drain gives the entry and every count back.
#[test]
fn a_call_killed_after_its_charge_never_returns_and_the_drain_gives_all_back() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 1, &a, (Class::Broker, pages(16))).expect("room");
    drop(h.books.keep_promise(&t, HostPromise::new(&h.promised, pages(16))));
    assert!(h.books.charge(&t, 1 << 20).is_some());
    orphan(&mut h, 1);
    assert_eq!(h.lines, vec!["[STAGE] orphan pid=1"], "the line the stage lane reads");
    step_dying(&mut h, 0);
    let counts = (h.books.entries(), h.books.class_frames, h.books.class_entries);
    assert_eq!(counts, (0, [0; 3], [0; 3]), "the entry kept past the kill");
    assert_eq!((a.charge().entries, a.charge().frames, h.promised.get()), ([0; 3], [0; 3], 0));
}

/// The same kill, at a yield of the search of the claim: the thread parks,
/// here an unwind that never returns to the flow. Five such kills in a row
/// never fill the four broker entries.
#[test]
fn a_call_killed_at_a_yield_of_its_claim_search_leaves_nothing_charged() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    for pid in 1..=5 {
        let t = take(&mut h, pid, &a, (Class::Broker, pages(16))).expect("room");
        assert!(pace(&mut h, &t).is_ok());
        h.at_search = Some(Box::new(|_| std::panic::panic_any("parked at a yield")));
        let parked = catch_unwind(AssertUnwindSafe(|| claim(&mut h, &t, 1 << 20, 0)));
        assert!(parked.is_err(), "the claim returned after the kill");
        orphan(&mut h, pid);
        step_dying(&mut h, 0);
    }
    assert_eq!((h.books.entries(), h.books.class_frames, h.runs.len()), (0, [0; 3], 0));
    assert_eq!((a.charge().entries, a.charge().frames, h.promised.get()), ([0; 3], [0; 3], 0));
}

#[test]
fn a_unit_that_cannot_be_zeroed_withholds_its_run_and_counts_it_lost() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 1, &a, (Class::Spawn, pages(40))).expect("room");
    assert!(pace(&mut h, &t).is_ok());
    assert!(claim(&mut h, &t, 1 << 20, 0).is_ok());
    h.refuse_zero = true;
    finish(&mut h, t);
    assert_eq!((h.freed(), h.books.lost, h.books.entries()), (0, 40, 0));
    assert_eq!((a.charge().entries, a.charge().frames), ([0; 3], [0; 3]));
    assert_eq!(h.lines, vec!["[STAGE] run withheld pages=40 lost=40"]);
    orphan(&mut h, 1);
}

/// Minor 6 of the re-review: a promise refused to keep the reserve says so,
/// the one ENOMEM of the claim the stage lane tells apart, with its parent.
#[test]
fn a_promise_refused_for_the_reserve_is_told() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, 1, &a, (Class::Broker, pages(16))).expect("room");
    assert!(pace(&mut h, &t).is_ok());
    h.refuse_promises = true;
    assert!(claim(&mut h, &t, 1 << 20, 9).is_err());
    assert_eq!(h.lines, vec!["[STAGE] promise refused pages=16 parent=9"]);
    finish(&mut h, t);
    // The parent named is the sender the installer loads for, attested at step 2.
    let route = include_str!("../../../../src/syscall/microkernel/capsule_load/staged/route.rs");
    assert!(route.contains("stage::claim(t, self.req.on_behalf_of)"));
}
