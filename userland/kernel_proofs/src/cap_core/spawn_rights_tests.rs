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

//! No right is gained across a spawn (process/core/table/create.rs and
//! inherit.rs, capabilities::held, over core::life, core::step and
//! core::rendezvous as the kernel calls them). A spawned process opens an
//! empty table, its class mask the capability word it inherited, which is
//! its parent's bounded by the ambient set: no handle of the parent comes
//! with it. A thread spawned into a process acts through that process's
//! table, with the rights it holds and no more. A capability reaches the
//! child only by a transfer, and lands with the rights it had, never more;
//! a child whose mask lacks the class is refused it. A lower word takes
//! the capability away, and a process opened later on the child's pid
//! starts empty. Each for both kinds and every set of rights their kind
//! has.

use super::core_rule::ipc::{
    IpcError, Msg, RIGHT_GRANT, RIGHT_RECV, RIGHT_SEND, RIGHT_SIGNAL, RIGHT_WAIT,
};
use super::core_rule::life::{close, open, run, Held};
use super::core_rule::look::identify;
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::mask::set_mask;
use super::core_rule::member::join;
use super::core_rule::rendezvous::{receive, send, Now};
use super::core_rule::waits::Refused;
use super::core_rule::{Call, CapError, SlotRef, KIND_ENDPOINT, KIND_NOTIFICATION};

const CREATE: &str = include_str!("../../../../src/process/core/table/create.rs");
const INHERIT: &str = include_str!("../../../../src/process/core/table/inherit.rs");
const HELD: &str = include_str!("../../../../src/capabilities/held.rs");
const THREAD: &str = include_str!("../../../../src/process/core/table/thread_spawn.rs");

fn flat(s: &str) -> String {
    s.split_whitespace().collect()
}

const IPC: u64 = 1 << CLASS_IPC;
/// P, the parent, and a thread spawned into it; C, the child, and its
/// thread. P: the capability under test at 1, its copy of C's endpoint at
/// 3, a spare at 4. C: its endpoint at 1, the slot a capability lands in
/// at 5.
const P: u32 = 1;
const KP: usize = 0x91;
const PT: u32 = 100;
const PT2: u32 = 101;
const C: u32 = 2;
const KC: usize = 0x92;
const CT: u32 = 200;
const UNDER: u32 = 1;
const TO_C: u32 = 3;
const SPARE: u32 = 4;
const CEP: u32 = 1;
const LAND: u32 = 5;

fn all(kind: u8) -> u16 {
    if kind == KIND_ENDPOINT {
        RIGHT_SEND | RIGHT_RECV | RIGHT_GRANT
    } else {
        RIGHT_SIGNAL | RIGHT_WAIT
    }
}

/// Every set of the rights `kind` has.
fn subsets(kind: u8) -> impl Iterator<Item = u16> {
    (0..=all(kind)).filter(move |r| r & !all(kind) == 0)
}

/// P holds a capability of `kind` with exactly `rights` at 1, and its
/// thread; C is spawned with `mask` and has nothing yet but what it makes.
fn world(kind: u8, rights: u16, mask: u64) -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, P, KP, IPC, 16);
    join(&mut h, P, KP, PT);
    make(&mut h, P, KP, kind, 9).unwrap();
    let all_rights = h.tables[P as usize].slots[9].unwrap().rights;
    assert_eq!(all_rights, all(kind));
    run(&mut h, P, KP, Call::Copy { src: 9, dst: UNDER, rights }).unwrap();
    // The spawn: a table opened for C with the word it inherited.
    open(&mut h, C, KC, mask, 16);
    join(&mut h, C, KC, CT);
    h
}

#[test]
fn a_spawned_process_opens_an_empty_table_masked_by_its_inherited_word() {
    let c = flat(CREATE);
    let caps = c
        .find("letcaps=compute_inherited_caps(pid,parent_pid);")
        .expect("the word is the inherited one");
    let opened = c
        .find("crate::capabilities::held::open_process(pid,key,caps)")
        .expect("the table opens with it");
    assert!(caps < opened);
    let i = flat(INHERIT);
    assert!(i.contains(
        "pub(crate)fnapply_inherit_bound(parent_caps:u64)->u64{parent_caps&inheritable_bound()}"
    ));
    assert!(i.contains("fninheritable_bound()->u64{AMBIENT_CAPS}"));
    let held = flat(HELD);
    assert!(
        held.contains("open(held,pid,key,classes,OPEN_SLOTS);"),
        "open_process opens a table of its own"
    );
    assert!(flat(THREAD)
        .contains("crate::capabilities::held::join_thread(thread.thread_group_id(),key,tid)"));
    for kind in [KIND_ENDPOINT, KIND_NOTIFICATION] {
        for rights in subsets(kind) {
            let h = world(kind, rights, IPC);
            let held: Vec<usize> = (0..h.tables[C as usize].slots.len())
                .filter(|&s| h.tables[C as usize].slots[s].is_some())
                .collect();
            assert!(
                held.is_empty(),
                "kind {kind} rights {rights:#b}: the child began holding {held:?}"
            );
            assert_eq!(h.tables[C as usize].mask, IPC, "the child's mask is its word");
        }
    }
}

#[test]
fn a_spawned_thread_acts_with_the_rights_its_process_holds_and_no_more() {
    for kind in [KIND_ENDPOINT, KIND_NOTIFICATION] {
        for rights in subsets(kind) {
            let mut h = world(kind, rights, IPC);
            join(&mut h, P, KP, PT2);
            assert_eq!(
                identify(&h, P, KP, UNDER).unwrap(),
                (kind, rights, 0),
                "the thread sees what P holds"
            );
            for asked in subsets(kind) {
                let got = run(&mut h, P, KP, Call::Copy { src: UNDER, dst: SPARE, rights: asked });
                if asked & !rights == 0 {
                    assert_eq!(got, Ok(()));
                    assert_eq!(identify(&h, P, KP, SPARE).unwrap().1, asked);
                    run(&mut h, P, KP, Call::Delete { slot: SPARE }).unwrap();
                } else {
                    assert_eq!(
                        got,
                        Err(Refused::Cap(CapError::RightsGrow)),
                        "kind {kind}: {rights:#b} copied as {asked:#b}"
                    );
                    assert!(h.tables[P as usize].slots[SPARE as usize].is_none());
                }
            }
        }
    }
}

/// C opens its endpoint and waits to receive into `LAND`; P holds a copy
/// of it with Send and Grant at `TO_C`.
fn channel(h: &mut Held) {
    make(h, C, KC, KIND_ENDPOINT, CEP).unwrap();
    let mut k = h.tables[C as usize].slots[CEP as usize].unwrap();
    k.rights = RIGHT_SEND | RIGHT_GRANT;
    k.parent = Some(SlotRef { pid: C, handle: CEP });
    h.tables[P as usize].slots[TO_C as usize] = Some(k);
    super::core_rule::links::rebuild(&mut h.tables);
    assert_eq!(receive(h, C, KC, CT, CEP, LAND).unwrap().now, Now::Wait);
}

#[test]
fn a_capability_reaches_the_child_only_by_transfer_with_the_rights_it_had() {
    for kind in [KIND_ENDPOINT, KIND_NOTIFICATION] {
        for rights in subsets(kind) {
            let mut h = world(kind, rights, IPC);
            channel(&mut h);
            send(&mut h, P, KP, PT, TO_C, Msg::EMPTY, false, UNDER).unwrap();
            let landed = identify(&h, C, KC, LAND).unwrap();
            assert_eq!(landed, (kind, rights, 0), "kind {kind}: {rights:#b} landed as {landed:?}");
            assert_eq!(
                identify(&h, P, KP, UNDER).unwrap(),
                (kind, rights, 0),
                "the sender kept its own"
            );
            // What landed passes on no more than it holds.
            for asked in subsets(kind) {
                let got = run(&mut h, C, KC, Call::Copy { src: LAND, dst: 6, rights: asked });
                assert_eq!(
                    got.is_ok(),
                    asked & !rights == 0,
                    "kind {kind}: landed {rights:#b} copied as {asked:#b}"
                );
                let _ = run(&mut h, C, KC, Call::Delete { slot: 6 });
            }
        }
    }
}

#[test]
fn a_child_whose_mask_lacks_the_class_is_refused_it() {
    for kind in [KIND_ENDPOINT, KIND_NOTIFICATION] {
        for rights in subsets(kind) {
            // C holds the class to make its endpoint, then its word drops
            // the class of what is sent: here, the word drops all but the
            // endpoint's own, which is the same class, so a mask of none.
            let mut h = world(kind, rights, IPC);
            channel(&mut h);
            h.tables[C as usize].mask = 0;
            let got = send(&mut h, P, KP, PT, TO_C, Msg::EMPTY, false, UNDER);
            assert_eq!(
                got.map(|w| w.now),
                Err(Refused::Ipc(IpcError::NoLanding)),
                "kind {kind} rights {rights:#b}"
            );
            assert!(
                h.tables[C as usize].slots[LAND as usize].is_none(),
                "a refused capability landed"
            );
            assert_eq!(identify(&h, P, KP, UNDER).unwrap(), (kind, rights, 0));
        }
    }
}

#[test]
fn a_lower_word_takes_the_capability_away_and_a_reused_pid_starts_empty() {
    for kind in [KIND_ENDPOINT, KIND_NOTIFICATION] {
        for rights in subsets(kind) {
            let mut h = world(kind, rights, IPC);
            channel(&mut h);
            send(&mut h, P, KP, PT, TO_C, Msg::EMPTY, false, UNDER).unwrap();
            assert!(set_mask(&mut h, C, KC, 0) > 0, "a lower word took nothing");
            assert_eq!(
                identify(&h, C, KC, LAND),
                Err(CapError::Empty),
                "kind {kind}: the capability stayed"
            );
            close(&mut h, C, KC);
            open(&mut h, C, KC + 1, IPC, 16);
            assert!(
                h.tables[C as usize].slots.iter().all(Option::is_none),
                "a new process on the pid began holding"
            );
            assert_eq!(
                identify(&h, P, KP, UNDER).unwrap(),
                (kind, rights, 0),
                "the parent kept its own"
            );
        }
    }
}
