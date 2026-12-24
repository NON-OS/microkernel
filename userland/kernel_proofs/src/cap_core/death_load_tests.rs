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

//! The deaths of death_leak_tests on eight threads at once, each with a
//! process of its own: a process killed while its thread is blocked in
//! each object call (a send, a call queued, a call taken and owed, a
//! receive, a receive with a slot to land a capability in, a wait on a
//! notification) leaves no waiter, handle or byte behind, while the
//! other seven block and die around it. The thread blocks under one hold
//! of the lock and dies under a later one, so other processes run
//! between. Each death wakes no thread of another process; at the end,
//! past a sweep, the counts are what they were before and the heap, the
//! bytes every thread holds summed, grows by no more than the tables kept
//! by object index can hold.

use std::sync::{Arc, Mutex};
use std::thread;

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

const WORKERS: u32 = 8;
const ROUNDS: usize = 12_500;
const WARM: usize = 200;
const CALLS: usize = 6;

/// As death_leak_tests: every table by object index, at every index of
/// the pool, and a quarter more.
fn pool_bound() -> i64 {
    use std::mem::size_of;
    let per_index = size_of::<u64>()
        + size_of::<u8>()
        + size_of::<bool>()
        + size_of::<u32>()
        + size_of::<u32>()
        + size_of::<Queue>()
        + size_of::<u64>()
        + size_of::<Vec<u32>>()
        + 4 * size_of::<u32>();
    (OBJECTS * per_index * 5 / 4) as i64
}

/// A serves every worker, one endpoint and one server thread each, so a
/// call of one worker's process is never taken by another's server.
const A: u32 = 1;
const KA: usize = 0xA1;

fn server(w: u32) -> u32 {
    100 + w
}
fn ep(w: u32) -> u32 {
    1 + w
}
/// Worker `w`'s process: its pid, reused each round, and its thread.
fn d(w: u32) -> u32 {
    2 + w
}
fn dt(w: u32) -> u32 {
    200 + w
}
fn dkey(w: u32, n: usize) -> usize {
    0xD000_0000 + ((w as usize) << 24) + n
}

fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, A, KA, 1 << CLASS_IPC, 16);
    for w in 0..WORKERS {
        join(&mut h, A, KA, server(w));
        make(&mut h, A, KA, KIND_ENDPOINT, ep(w)).unwrap();
    }
    h
}

#[derive(Debug, PartialEq)]
struct Count {
    handles: usize,
    objects: usize,
    charged: Vec<u32>,
    inside: usize,
    listed: usize,
    via: usize,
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
        charged: (0..=d(WORKERS - 1)).map(|p| h.quota.of(p)).collect(),
        inside: h.waits.actor.iter().filter(|a| a.is_some()).count(),
        listed: h.waits.note.iter().map(Vec::len).sum(),
        via: h.waits.via.iter().filter(|v| v.is_some()).count(),
        queued: h.ipc.queues.iter().filter(|q| q.head.is_some()).count(),
        owed: h.ipc.reply_to.iter().filter(|r| r.is_some()).count(),
        kept: h.ipc.inbox.iter().filter(|m| m.is_some()).count(),
        members: h.members.iter().map(Vec::len).sum(),
    }
}

/// Worker `w`'s process opens, holds a copy of its endpoint of A, and its
/// thread blocks in the call `n` picks. Returns whether A took the call
/// and owes the answer.
fn block(h: &mut Held, w: u32, n: usize) -> bool {
    let (p, k, t, e) = (d(w), dkey(w, n), dt(w), ep(w));
    open(h, p, k, 1 << CLASS_IPC, 8);
    join(h, p, k, t);
    let mut cap = h.tables[A as usize].slots[e as usize].unwrap();
    cap.rights = RIGHT_SEND;
    cap.parent = Some(SlotRef { pid: A, handle: e });
    h.tables[p as usize].slots[1] = Some(cap);
    super::core_rule::links::rebuild(&mut h.tables);
    make(h, p, k, KIND_NOTIFICATION, 4).unwrap();
    match n % CALLS {
        0 => {
            // A send, no one receiving.
            assert_eq!(send(h, p, k, t, 1, Msg::EMPTY, false, 0).unwrap().now, Now::Wait);
        }
        1 => {
            // A call queued.
            assert_eq!(send(h, p, k, t, 1, Msg::EMPTY, true, 0).unwrap().now, Now::Wait);
        }
        2 => {
            // A takes the call and owes the answer.
            assert_eq!(receive(h, A, KA, server(w), e, 0).unwrap().now, Now::Wait);
            send(h, p, k, t, 1, Msg::EMPTY, true, 0).unwrap();
            assert!(matches!(poll(h, A, KA, server(w)), Polled::Done(Some(_))));
            return true;
        }
        3 => {
            // A receive on an endpoint of its own.
            make(h, p, k, KIND_ENDPOINT, 2).unwrap();
            assert_eq!(receive(h, p, k, t, 2, 0).unwrap().now, Now::Wait);
        }
        4 => {
            // The same, with a slot for a capability to land in.
            make(h, p, k, KIND_ENDPOINT, 2).unwrap();
            assert_eq!(receive(h, p, k, t, 2, 5).unwrap().now, Now::Wait);
        }
        _ => {
            // A wait on a notification of its own.
            make(h, p, k, KIND_NOTIFICATION, 3).unwrap();
            assert_eq!(wait(h, p, k, t, 3, true).unwrap(), 0);
        }
    }
    false
}

/// The process dies as the kernel ends one: its thread leaves, then the
/// leader, which closes the table, and the threads it held are released.
fn die(h: &mut Held, w: u32, n: usize, owes: bool) {
    let (p, k, t) = (d(w), dkey(w, n), dt(w));
    assert!(!leave(h, p, k, t));
    // A thread that has left is inside no call and listed for no signal,
    // though its process lives on until the leader leaves.
    assert!(
        h.waits.actor[t as usize].is_none(),
        "worker {w} round {n}: a thread that left is inside a call"
    );
    assert!(
        h.waits.via.get(t as usize).map_or(true, Option::is_none),
        "worker {w} round {n}: a thread that left is listed"
    );
    // Every list of waiters, each 64th round: there are as many as objects.
    if n % 64 == 0 {
        assert!(
            h.waits.note.iter().all(|l| !l.contains(&t)),
            "worker {w} round {n}: a thread that left is on a list of waiters"
        );
    }
    assert!(leave(h, p, k, p), "worker {w} round {n}: the table did not close");
    for r in released(h) {
        let other = (0..WORKERS).any(|o| o != w && (r == dt(o) || r == server(o)));
        assert!(!other, "worker {w} round {n}: its death woke thread {r} of another");
    }
    if owes {
        assert!(
            reply(h, A, KA, server(w), Msg::EMPTY).is_err(),
            "worker {w} round {n}: a reply reached a dead caller"
        );
    }
    let s = server(w) as usize;
    let tu = t as usize;
    assert!(
        h.waits.thread(server(w)).is_none(),
        "worker {w} round {n}: A's server is left inside a call"
    );
    assert!(h.ipc.reply_to[s].is_none(), "worker {w} round {n}: A still owes a reply");
    assert!(h.waits.actor[tu].is_none(), "worker {w} round {n}: the dead thread is inside a call");
    assert!(
        h.waits.via.get(tu).map_or(true, Option::is_none),
        "worker {w} round {n}: the dead thread is listed"
    );
    assert!(
        matches!(h.ipc.th[tu], super::core_rule::ipc::TState::Running)
            && h.ipc.next[tu].is_none()
            && h.ipc.inbox[tu].is_none()
            && h.ipc.reply_to[tu].is_none(),
        "worker {w} round {n}: the dead thread keeps a call's state"
    );
    assert!(h.members[p as usize].is_empty(), "worker {w} round {n}: a member is left");
    assert!(
        h.tables[p as usize].slots.iter().all(Option::is_none),
        "worker {w} round {n}: a handle is left"
    );
    let e = h.tables[A as usize].slots[ep(w) as usize].unwrap().object;
    assert!(
        h.ipc.queues[super::core_rule::ipc::ix(e)].head.is_none(),
        "worker {w} round {n}: a thread is left queued"
    );
}

fn run(world: &Mutex<Held>, w: u32, first: usize, rounds: usize) {
    for n in first..first + rounds {
        let owes = block(&mut world.lock().unwrap(), w, n);
        thread::yield_now();
        let mut h = world.lock().unwrap();
        die(&mut h, w, n, owes);
        if n % 2_500 == 0 {
            let bad = super::invariants::broken(&h);
            assert!(bad.is_empty(), "worker {w} round {n}: {bad:?}");
        }
    }
}

#[test]
fn processes_killed_mid_call_on_eight_threads_keep_no_waiter_handle_or_byte() {
    let mut h = world();
    for w in 0..WORKERS {
        for n in ROUNDS + 1..ROUNDS + 1 + WARM {
            let owes = block(&mut h, w, n);
            die(&mut h, w, n, owes);
        }
    }
    let before = count(&mut h);
    let world = Arc::new(Mutex::new(h));
    let bytes = live_bytes();
    let workers: Vec<_> = (0..WORKERS)
        .map(|w| {
            let world = world.clone();
            thread::spawn(move || {
                let bytes = live_bytes();
                run(&world, w, 1, ROUNDS);
                live_bytes() - bytes
            })
        })
        .collect();
    let mut grown: i64 = workers.into_iter().map(|t| t.join().unwrap()).sum();
    let after = count(&mut world.lock().unwrap());
    grown += live_bytes() - bytes;
    assert_eq!(after, before, "{} deaths mid-call kept something", WORKERS as usize * ROUNDS);
    assert!(grown <= pool_bound(), "the heap grew {grown} bytes, past {}", pool_bound());
}
