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

//! Condition 3 of the second review: no count keys on a pid. Thread M runs
//! as pid L, is finalized while its run is staged, and pid L is handed out
//! again: the new process has a new account reading 0, the check at the
//! reuse finds nothing `Live`, and the run of M is freed once by the drain.
//! A `Live` entry found at a reuse is told and left as it is.

use super::host::{pages, Host};
use super::stage::account::StageAccount;
use super::stage::entry::State;
use super::stage::flow::{check_reused, finish, orphan, step_dying};
use super::stage::flow_call::{claim, pace};
use super::stage::flow_take::take;
use super::stage_bounds::Class;

const L: u32 = 40;

#[test]
fn a_pid_handed_out_again_gets_a_new_account_and_the_old_run_is_freed_once() {
    let mut h = Host::new();
    let old = StageAccount::open().expect("a token");
    let m = take(&mut h, L, &old, (Class::Spawn, pages(32))).expect("room");
    assert!(pace(&mut h, &m).is_ok());
    assert!(claim(&mut h, &m, 1 << 20, 0).is_ok());
    orphan(&mut h, L);
    check_reused(&mut h, L);
    assert_eq!(h.lines, vec![format!("[STAGE] orphan pid={L}")], "the check told nothing");
    let new = StageAccount::open().expect("a token");
    assert_ne!(new.token(), old.token());
    assert_eq!((new.charge().entries, new.charge().frames), ([0; 3], [0; 3]));
    let again = take(&mut h, L, &new, (Class::Spawn, pages(16))).expect("room");
    assert_eq!(new.charge().entries, [0, 1, 0]);
    assert_eq!(old.charge().frames, [0, 32, 0]);
    step_dying(&mut h, 0);
    assert_eq!(h.freed(), 0);
    step_dying(&mut h, 1);
    assert_eq!(h.freed(), 1);
    assert_eq!((old.charge().entries, old.charge().frames), ([0; 3], [0; 3]));
    let live = h.books.slots.iter().flatten().find(|e| e.pid == L).expect("the new entry");
    assert_eq!(live.state, State::Live);
    finish(&mut h, again);
    assert_eq!((h.books.entries(), new.charge().entries), (0, [0; 3]));
}

#[test]
fn a_live_entry_at_a_reuse_is_told_and_never_touched() {
    let mut h = Host::new();
    let a = StageAccount::open().expect("a token");
    let t = take(&mut h, L, &a, (Class::Broker, pages(16))).expect("room");
    assert!(pace(&mut h, &t).is_ok());
    assert!(claim(&mut h, &t, 1 << 20, 0).is_ok());
    check_reused(&mut h, L);
    assert_eq!(h.lines, vec![format!("[STAGE] live entry at reuse pid={L}")]);
    for cpu in 0..4 {
        step_dying(&mut h, cpu);
    }
    let e = h.books.slots.iter().flatten().next().expect("the entry");
    assert_eq!((e.state, e.zeroed, h.freed()), (State::Live, 0, 0));
    finish(&mut h, t);
    assert_eq!(h.freed(), 1);
}
