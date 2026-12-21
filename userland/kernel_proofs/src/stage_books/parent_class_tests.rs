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

//! The class and the parent of a broker load (ADR 0004, installer page,
//! rule 4, and C1 and C2 of the fourth review): the load is charged to the
//! class of the parent the installer serves, never the broker share for a
//! parent that holds no `SpawnWindow`; and the parent binds only while the
//! call the installer took last is its own, owed its reply, not taken and
//! not given up, from a process live, not torn down and started by the time
//! the call was queued. Mounted in `ipc_reply_token`, beside the queues.

use super::model::Server;
use super::served::{dequeued, served_call};
use super::stage_bounds::Class;
use crate::capabilities::Capability;

#[path = "../../../../src/syscall/microkernel/capsule_load/staged/class.rs"]
mod class;
#[path = "../../../../src/kernel_core/process_spawn/capsule_spawn/parent_rule.rs"]
mod parent_rule;

use class::class_of;
use parent_rule::{binds, Named};

const PARENT: u32 = 40;
const LIVE: Named = Named { live: true, torn_down: false, started_ms: 0 };

/// The installer took the call of `PARENT` carrying token 5, queued at 100.
fn serving() -> Server {
    let mut s = Server::default();
    s.call_from(PARENT, "parent", 5);
    s.queue().expect("the queue").calls.iter_mut().for_each(|e| e.queued_ms = 100);
    s.serve(5);
    s
}

#[test]
fn a_load_is_charged_to_the_class_of_its_parent() {
    let (window, spawn) = (Capability::SpawnWindow.bit(), Capability::ProcessSpawn.bit());
    assert_eq!(class_of(window), Class::Broker);
    assert_eq!(class_of(window | spawn), Class::Broker);
    assert_eq!(class_of(spawn), Class::Spawn, "never the broker share");
    assert_eq!(
        class_of(Capability::SpawnBroker.bit()),
        Class::Open,
        "the caps of the broker count for nothing"
    );
    assert_eq!(class_of(0), Class::Open);
}

/// C1 (a): a receive by the pid of the installer plus 1 024 between its
/// dequeue and its load leaves the load bound to its parent.
#[test]
fn an_alias_receive_leaves_the_parent_bound() {
    let mut s = serving();
    let alias = s.pid + 1024;
    s.queues.entry(alias).or_default();
    dequeued(&mut s.queues, alias, 0);
    let queued = served_call(&s.queues, s.pid, PARENT);
    assert_eq!(queued, Some(100));
    assert!(binds(Some(LIVE), queued));
}

/// C1 (b): a parent with no call served, or whose call is not the one
/// served, binds nothing: EPERM; a call not owed is the test below.
#[test]
fn a_parent_with_no_owed_call_is_refused() {
    let mut s = Server::default();
    s.call_from(PARENT, "parent", 5);
    assert!(!binds(Some(LIVE), served_call(&s.queues, s.pid, PARENT)), "queued, not served");
    let mut s = serving();
    assert!(!binds(Some(LIVE), served_call(&s.queues, s.pid, PARENT + 1)), "another pid");
    s.call_from(PARENT + 1, "other", 6);
    s.serve(6);
    assert!(!binds(Some(LIVE), served_call(&s.queues, s.pid, PARENT)), "a later call served");
}

/// C1 (c): a dequeue of a kernel sender after the call sets `served` to 0,
/// and the load is refused.
#[test]
fn a_kernel_sender_dequeue_after_the_call_unbinds_the_parent() {
    let mut s = serving();
    s.serve(0);
    assert_eq!(served_call(&s.queues, s.pid, PARENT), None);
}

/// Rule 4 and C2: a parent started after the call was queued, torn down,
/// a zombie or gone is refused, at the start and again at step 11.
#[test]
fn a_parent_started_late_or_ending_is_refused() {
    let queued = Some(100);
    assert!(binds(Some(Named { started_ms: 100, ..LIVE }), queued));
    assert!(!binds(Some(Named { started_ms: 101, ..LIVE }), queued), "a pid handed out again");
    assert!(!binds(Some(Named { torn_down: true, ..LIVE }), queued));
    assert!(!binds(Some(Named { live: false, ..LIVE }), queued));
    assert!(!binds(None, queued));
    assert!(!binds(Some(LIVE), None));
}

/// A call given up or being answered binds only without the staged load.
#[test]
fn a_call_not_owed_binds_only_without_the_feature() {
    for flag in [
        |e: &mut super::entry::Entry| e.given_up = true,
        |e: &mut super::entry::Entry| e.taken = true,
    ] {
        let mut s = serving();
        s.queue().expect("the queue").calls.iter_mut().for_each(flag);
        let queued = served_call(&s.queues, s.pid, PARENT);
        assert_eq!(queued.is_some(), cfg!(not(feature = "nonos-staged-load")));
    }
}
