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

//! Handles sent over IPC that no one takes, on eight threads at once
//! (core::rendezvous::send carrying a capability, member::leave as the
//! kernel ends a process, a revoke and delete as the receiver closes its
//! endpoint, notice::released after each). Each worker has a sender S
//! that makes a notification every round and a receiver R, a new process
//! each round, blocked in a receive with a slot to land a capability in.
//! The copy lands at the send, so a handle never taken is one in a slot
//! of a receiver that never takes its message: R dies with it there, or
//! closes its endpoint and then dies; or R closes its endpoint, or dies,
//! before the send, which is then refused and makes no copy. After each
//! round no slot of any process holds a copy of S's notification and S
//! keeps its own; at the end, past a sweep, the counts are what they were
//! before and the heap, summed over every thread, grows by no more than
//! the tables kept by object index can hold.

use std::sync::{Arc, Mutex};
use std::thread;

use super::core_rule::ipc::{ix, Msg, Queue, RIGHT_GRANT, RIGHT_SEND};
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::{join, leave};
use super::core_rule::notice::released;
use super::core_rule::objects::OBJECTS;
use super::core_rule::rendezvous::{receive, send, Now};
use super::core_rule::sweep::sweep;
use super::core_rule::{Call, SlotRef, KIND_ENDPOINT, KIND_NOTIFICATION};
use crate::proofs::proofs_4::ipc_wipe::watch::live_bytes;

const WORKERS: u32 = 8;
const ROUNDS: usize = 12_500;
const WARM: usize = 200;
const WAYS: usize = 4;
/// S: its notification at 2, its copy of R's endpoint at 3. R: its
/// endpoint at 1, the slot its receive lands a capability in at 5.
const NOTE: u32 = 2;
const EP_COPY: u32 = 3;
const EP: u32 = 1;
const LAND: u32 = 5;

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

fn s(w: u32) -> u32 {
    1 + w
}
fn skey(w: u32) -> usize {
    0x5000 + w as usize
}
fn st(w: u32) -> u32 {
    100 + w
}
fn r(w: u32) -> u32 {
    20 + w
}
fn rkey(w: u32, n: usize) -> usize {
    0xE000_0000 + ((w as usize) << 24) + n
}
fn rt(w: u32) -> u32 {
    300 + w
}

fn world() -> Held {
    let mut h = Held::new(0, 0);
    for w in 0..WORKERS {
        open(&mut h, s(w), skey(w), 1 << CLASS_IPC, 8);
        join(&mut h, s(w), skey(w), st(w));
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
        charged: (0..=r(WORKERS - 1)).map(|p| h.quota.of(p)).collect(),
        inside: h.waits.actor.iter().filter(|a| a.is_some()).count(),
        listed: h.waits.note.iter().map(Vec::len).sum(),
        queued: h.ipc.queues.iter().filter(|q| q.head.is_some()).count(),
        owed: h.ipc.reply_to.iter().filter(|r| r.is_some()).count(),
        kept: h.ipc.inbox.iter().filter(|m| m.is_some()).count(),
        members: h.members.iter().map(Vec::len).sum(),
    }
}

/// The slots, in every table, that name S's notification other than its own.
fn copies(h: &Held, w: u32, note: u64) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (p, t) in h.tables.iter().enumerate() {
        for (i, k) in t.slots.iter().enumerate() {
            if k.is_some_and(|k| k.object == note) && !(p == s(w) as usize && i == NOTE as usize) {
                out.push((p, i));
            }
        }
    }
    out
}

/// R closes its endpoint: everything derived from it, S's copy too, then
/// the endpoint itself.
fn close_endpoint(h: &mut Held, w: u32, n: usize) {
    run(h, r(w), rkey(w, n), Call::Revoke { slot: EP }).unwrap();
    run(h, r(w), rkey(w, n), Call::Delete { slot: EP }).unwrap();
    drop(released(h));
}

/// What another worker's threads are doing: their call, its state, a
/// message kept for them and what R's landing slot holds.
fn others(h: &Held, w: u32) -> Vec<String> {
    let mut out = Vec::new();
    for o in (0..WORKERS).filter(|&o| o != w) {
        for t in [rt(o), st(o)] {
            let t = t as usize;
            let th = h.ipc.th.get(t).copied();
            let actor = h.waits.actor.get(t).copied().flatten();
            let kept = h.ipc.inbox.get(t).copied().flatten();
            out.push(format!("{t}: {th:?} {actor:?} {kept:?}"));
        }
        let land = h.tables.get(r(o) as usize).and_then(|t| t.slots.get(LAND as usize).copied());
        out.push(format!("{land:?}"));
    }
    out
}

/// R ends as the kernel ends a process: its thread, then its leader. The
/// end changes nothing another worker's threads are doing. A thread of
/// another whose call is done may be woken again; it finds its call as
/// it was.
fn die(h: &mut Held, w: u32, n: usize) {
    let was = others(h, w);
    assert!(!leave(h, r(w), rkey(w, n), rt(w)));
    assert!(leave(h, r(w), rkey(w, n), r(w)), "worker {w} round {n}: R's table did not close");
    drop(released(h));
    assert_eq!(others(h, w), was, "worker {w} round {n}: R's end changed another worker's call");
}

/// S's thread sends its notification over its copy of R's endpoint.
fn give(h: &mut Held, w: u32) -> bool {
    match send(h, s(w), skey(w), st(w), EP_COPY, Msg::EMPTY, false, NOTE) {
        Ok(went) => {
            assert_eq!(went.now, Now::Done(None), "worker {w}: a send carrying a handle blocked");
            true
        }
        Err(_) => false,
    }
}

/// R opens and blocks in a receive; S makes a notification and holds a
/// copy of R's endpoint. Returns the notification and the endpoint.
fn set_up(h: &mut Held, w: u32, n: usize) -> (u64, u64) {
    let (p, k) = (r(w), rkey(w, n));
    open(h, p, k, 1 << CLASS_IPC, 8);
    join(h, p, k, rt(w));
    let ep = make(h, p, k, KIND_ENDPOINT, EP).unwrap();
    let mut cap = h.tables[p as usize].slots[EP as usize].unwrap();
    cap.rights = RIGHT_SEND | RIGHT_GRANT;
    cap.parent = Some(SlotRef { pid: p, handle: EP });
    h.tables[s(w) as usize].slots[EP_COPY as usize] = Some(cap);
    super::core_rule::links::rebuild(&mut h.tables);
    let note = make(h, s(w), skey(w), KIND_NOTIFICATION, NOTE).unwrap();
    assert_eq!(receive(h, p, k, rt(w), EP, LAND).unwrap().now, Now::Wait);
    (note, ep)
}

/// The first half of a round, under one hold of the lock: the handle is
/// sent, or the receiver goes, as `n` picks.
fn first(h: &mut Held, w: u32, n: usize) -> (u64, u64) {
    let (note, ep) = set_up(h, w, n);
    match n % WAYS {
        0 | 1 => {
            assert!(give(h, w), "worker {w} round {n}: the handle was not sent");
            let landed = h.tables[r(w) as usize].slots[LAND as usize];
            assert!(
                landed.is_some_and(|k| k.object == note),
                "worker {w} round {n}: the handle did not land"
            );
            assert!(
                h.ipc.inbox[rt(w) as usize].is_some(),
                "worker {w} round {n}: no message waits"
            );
            (note, ep)
        }
        2 => {
            close_endpoint(h, w, n);
            (note, ep)
        }
        _ => {
            die(h, w, n);
            (note, ep)
        }
    }
}

/// The second half, under a later hold: R closes its endpoint with the
/// message untaken, or S sends to a receiver that has gone; then R ends.
fn second(h: &mut Held, w: u32, n: usize, note: u64, ep: u64) {
    match n % WAYS {
        0 => die(h, w, n),
        1 => {
            close_endpoint(h, w, n);
            die(h, w, n);
        }
        2 => {
            assert!(!give(h, w), "worker {w} round {n}: a handle went to a closed endpoint");
            die(h, w, n);
        }
        _ => assert!(!give(h, w), "worker {w} round {n}: a handle went to a dead receiver"),
    }
    let left = copies(h, w, note);
    assert!(left.is_empty(), "worker {w} round {n}: copies of the handle left at {left:?}");
    assert!(
        h.tables[s(w) as usize].slots[NOTE as usize].is_some_and(|k| k.object == note),
        "worker {w} round {n}: S lost its own handle"
    );
    assert!(
        h.tables[r(w) as usize].slots.iter().all(Option::is_none),
        "worker {w} round {n}: a handle of R is left"
    );
    assert!(
        h.ipc.inbox[rt(w) as usize].is_none(),
        "worker {w} round {n}: R's untaken message is kept"
    );
    assert!(
        h.waits.actor[rt(w) as usize].is_none(),
        "worker {w} round {n}: R's thread is inside a call"
    );
    assert!(
        h.waits.actor[st(w) as usize].is_none(),
        "worker {w} round {n}: S's thread is inside a call"
    );
    assert!(h.ipc.queues[ix(ep)].head.is_none(), "worker {w} round {n}: a thread is left queued");
    // S lets go of its handles, so the next round starts from none.
    let _ = run(h, s(w), skey(w), Call::Delete { slot: EP_COPY });
    run(h, s(w), skey(w), Call::Delete { slot: NOTE }).unwrap();
}

fn rounds(world: &Mutex<Held>, w: u32, from: usize, n: usize) {
    for n in from..from + n {
        let (note, ep) = first(&mut world.lock().unwrap(), w, n);
        thread::yield_now();
        let mut h = world.lock().unwrap();
        second(&mut h, w, n, note, ep);
        if n % 2_500 == 0 {
            let bad = super::invariants::broken(&h);
            assert!(bad.is_empty(), "worker {w} round {n}: {bad:?}");
        }
    }
}

#[test]
fn handles_sent_and_never_taken_on_eight_threads_are_all_given_back() {
    let mut h = world();
    for w in 0..WORKERS {
        for n in ROUNDS + 1..ROUNDS + 1 + WARM {
            let (note, ep) = first(&mut h, w, n);
            second(&mut h, w, n, note, ep);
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
                rounds(&world, w, 1, ROUNDS);
                live_bytes() - bytes
            })
        })
        .collect();
    let mut grown: i64 = workers.into_iter().map(|t| t.join().unwrap()).sum();
    let after = count(&mut world.lock().unwrap());
    grown += live_bytes() - bytes;
    assert_eq!(after, before, "{} handles never taken kept something", WORKERS as usize * ROUNDS);
    assert!(grown <= pool_bound(), "the heap grew {grown} bytes, past {}", pool_bound());
}
