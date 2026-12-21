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

//! Condition 11 of the second review: an entry a handler left without
//! `finish` is reclaimed by the next call of its thread (ADR 0004, teardown
//! page, a stale entry): made `Dying` with its line, its records dropped and
//! its gate let go, then drained like any dying run.

use super::host::{pages, Host};
use super::stage::account::StageAccount;
use super::stage::entry::State;
use super::stage::flow::{finish, step_dying};
use super::stage::flow_call::{claim, keep_record, pace};
use super::stage::flow_take::take;
use super::stage_bounds::Class;

#[test]
fn a_leaked_entry_is_reclaimed_by_the_next_call_of_its_thread() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let leaked = take(&mut h, 9, &a, (Class::Spawn, pages(20))).expect("room");
    assert!(keep_record(&mut h, &leaked, vec![7; 100]).is_ok());
    assert!(pace(&mut h, &leaked).is_ok());
    assert!(claim(&mut h, &leaked, 1 << 20, 0).is_ok());
    assert!(pace(&mut h, &leaked).is_ok());
    assert_eq!(h.books.gate, [None, Some(1), None]);
    let next = take(&mut h, 9, &a, (Class::Spawn, pages(16))).expect("room");
    assert_eq!(h.lines, vec!["[STAGE] stale entry pid=9"]);
    assert_eq!(h.books.gate, [None; 3]);
    let old = h.books.slots.iter().flatten().find(|e| e.serial == 1).expect("the stale entry");
    assert_eq!((old.state, old.records.iter().flatten().count()), (State::Dying, 0));
    assert_eq!(a.charge().entries, [0, 2, 0]);
    step_dying(&mut h, 0);
    step_dying(&mut h, 0);
    assert_eq!((h.freed(), a.charge().entries, a.charge().frames), (1, [0, 1, 0], [0; 3]));
    finish(&mut h, next);
    assert_eq!(h.books.entries(), 0);
}

#[test]
fn another_thread_never_finds_its_entry_stale() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let mine = take(&mut h, 9, &a, (Class::Spawn, pages(16))).expect("room");
    let theirs = take(&mut h, 10, &a, (Class::Spawn, pages(16))).expect("room");
    assert!(h.lines.is_empty());
    assert!(h.books.slots.iter().flatten().all(|e| e.state == State::Live));
    finish(&mut h, theirs);
    finish(&mut h, mine);
    assert_eq!(h.books.entries(), 0);
}
