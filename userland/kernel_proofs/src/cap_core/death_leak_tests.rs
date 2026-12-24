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

//! No handle, object, wait or byte kept when a process dies mid-call, again
//! and again (member::leave as the kernel ends a process, thread by thread,
//! with notice::released after). Each round a process D opens, takes a copy
//! of the endpoint of a server A and dies with its thread inside a call: a
//! call queued on A's endpoint, a call A took and owes the answer to, a
//! receive on an endpoint of D's own, or a wait on a notification of its
//! own. After each death A's server is inside no call and owes no reply;
//! after 100,000, past a sweep such as the next make would run, the handles
//! held, the objects in use, each process's count of objects, the threads
//! inside a call, queued or listed, the replies owed and the messages kept
//! are what they were before, and the heap grows by no more than the
//! tables kept by object index can hold. The capability model has two kinds of
//! object, endpoints and notifications; both are made and left this way.

use super::core_rule::ipc::{Msg, Queue, RIGHT_SEND};
use super::core_rule::life::{open, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::{join, leave};
use super::core_rule::notice::{released, wait};
use super::core_rule::objects::OBJECTS;
use super::core_rule::rendezvous::{poll, receive, reply, send, Now, Polled};
use super::core_rule::sweep::sweep;
use super::core_rule::{SlotRef, KIND_ENDPOINT, KIND_NOTIFICATION};
use crate::proofs::proofs_4::ipc_wipe::watch::live_bytes;

const ROUNDS: usize = 100_000;
const WARM: usize = 1_000;
/// What the heap may grow by over the run, all of it in tables kept by
/// object index: each round D makes an object in its new table, which only
/// a sweep gives back once the pool is full, and a notification's list of
/// waiters keeps its room (four waiters) after its waiter has gone. Every
/// table by index, at every index of the pool, and a quarter more.
fn pool_bound() -> i64 {
    use std::mem::size_of;
    let per_index = size_of::<u64>() // generation
        + size_of::<u8>() // kind
        + size_of::<bool>() // in use
        + size_of::<u32>() // free list
        + size_of::<u32>() // maker
        + size_of::<Queue>() // endpoint queue
        + size_of::<u64>() // notification word
        + size_of::<Vec<u32>>() // its list of waiters
        + 4 * size_of::<u32>(); // and the room that list keeps
    (OBJECTS * per_index * 5 / 4) as i64
}

const A: u32 = 1;
const KA: usize = 0xA1;
/// A's server thread, and D: its pid, reused each round, and its thread.
const SERVER: u32 = 100;
const D: u32 = 2;
const DT: u32 = 200;
const EP: u32 = 1;

fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, A, KA, 1 << CLASS_IPC, 8);
    join(&mut h, A, KA, SERVER);
    make(&mut h, A, KA, KIND_ENDPOINT, EP).unwrap();
    h
}

#[derive(Debug, PartialEq)]
struct Count {
    handles: usize,
    objects: usize,
    charged: Vec<u32>,
    inside: usize,
    listed: usize,
    queued: usize,
    owed: usize,
    kept: usize,
    members: usize,
}

fn count(h: &mut Held) -> Count {
    sweep(&mut h.objects, &h.tables, &mut h.ipc, &mut h.notes, &h.waits.note, &mut h.quota);
    Count {
        handles: h.tables.iter().map(|t| t.slots.iter().filter(|s| s.is_some()).count()).sum(),
        objects: h.objects.used.iter().filter(|&&u| u).count(),
        charged: (0..=D).map(|p| h.quota.of(p)).collect(),
        inside: h.waits.actor.iter().filter(|a| a.is_some()).count(),
        listed: h.waits.note.iter().map(Vec::len).sum(),
        queued: h.ipc.queues.iter().filter(|q| q.head.is_some()).count(),
        owed: h.ipc.reply_to.iter().filter(|r| r.is_some()).count(),
        kept: h.ipc.inbox.iter().filter(|m| m.is_some()).count(),
        members: h.members.iter().map(Vec::len).sum(),
    }
}

/// D's key in round `n`: each round is a new process on the same pid.
fn dkey(n: usize) -> usize {
    0xD000_0000 + n
}

/// One round: D opens, holds a copy of A's endpoint, puts its thread inside
/// a call as `n` picks, and dies.
fn round(h: &mut Held, n: usize) {
    let k = dkey(n);
    open(h, D, k, 1 << CLASS_IPC, 8);
    join(h, D, k, DT);
    let mut ep = h.tables[A as usize].slots[EP as usize].unwrap();
    ep.rights = RIGHT_SEND;
    ep.parent = Some(SlotRef { pid: A, handle: EP });
    h.tables[D as usize].slots[EP as usize] = Some(ep);
    super::core_rule::links::rebuild(&mut h.tables);
    // An object of D's own every round, left for its end to give back.
    make(h, D, k, KIND_NOTIFICATION, 4).unwrap();
    let mut owes = false;
    match n % 4 {
        0 => {
            // A call queued on A's endpoint, no one receiving.
            let w = send(h, D, k, DT, EP, Msg::EMPTY, true, 0).unwrap();
            assert_eq!(w.now, Now::Wait);
        }
        1 => {
            // A takes the call and owes D the answer.
            assert_eq!(receive(h, A, KA, SERVER, EP, 0).unwrap().now, Now::Wait);
            send(h, D, k, DT, EP, Msg::EMPTY, true, 0).unwrap();
            assert!(matches!(poll(h, A, KA, SERVER), Polled::Done(Some(_))));
            owes = true;
        }
        2 => {
            // A receive on an endpoint of D's own.
            make(h, D, k, KIND_ENDPOINT, 2).unwrap();
            assert_eq!(receive(h, D, k, DT, 2, 0).unwrap().now, Now::Wait);
        }
        _ => {
            // A wait on a notification of D's own.
            make(h, D, k, KIND_NOTIFICATION, 3).unwrap();
            assert_eq!(wait(h, D, k, DT, 3, true).unwrap(), 0);
        }
    }
    // D dies, as the kernel ends a process: each thread leaves, then the
    // leader, which closes the table; the threads it held are released.
    assert!(!leave(h, D, k, DT));
    assert!(leave(h, D, k, D), "round {n}: D's table did not close");
    drop(released(h));
    if owes {
        // The answer A owed has no one to go to.
        assert!(
            reply(h, A, KA, SERVER, Msg::EMPTY).is_err(),
            "round {n}: a reply reached a dead caller"
        );
    }
    assert!(h.waits.thread(SERVER).is_none(), "round {n}: A's server is left inside a call");
    assert!(h.ipc.reply_to[SERVER as usize].is_none(), "round {n}: A still owes a reply");
    assert!(h.ipc.queues.iter().all(|q| q.head.is_none()), "round {n}: a thread left queued");
}

#[test]
fn a_process_that_dies_mid_call_keeps_no_handle_object_wait_or_byte() {
    let mut h = world();
    for n in 0..WARM {
        round(&mut h, ROUNDS + 1 + n);
    }
    let (before, bytes) = (count(&mut h), live_bytes());
    for n in 1..=ROUNDS {
        round(&mut h, n);
        if n % 25_000 == 0 {
            let bad = super::invariants::broken(&h);
            assert!(bad.is_empty(), "round {n}: {bad:?}");
        }
    }
    assert_eq!(count(&mut h), before, "{ROUNDS} deaths mid-call kept something");
    let grown = live_bytes() - bytes;
    assert!(grown <= pool_bound(), "the heap grew {grown} bytes, past {}", pool_bound());
}
