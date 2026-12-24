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

//! How a timed wait ends, on eight threads at once (core::rendezvous,
//! core::notice and member::leave under the one lock the kernel holds,
//! as capabilities::calls ends a wait: `give_up` once the deadline of a
//! receive has passed, the waiter unlisted once that of a notification
//! wait has). Each thread has a process of its own, a new one each round,
//! whose thread waits one of six ways: a receive whose time runs out; a
//! receive whose message lands just before its time runs out, which the
//! give-up must return, not lose; a notification wait whose time runs out;
//! one a signal ends; a receive whose process dies under it; and one whose
//! endpoint is revoked under it. The wait starts under one hold of the
//! lock and ends under another, so the other seven run between. After each
//! the thread is inside no call and listed for no signal and its queue is
//! empty; after 100,000, past a sweep, the counts are what they were and
//! the heap, summed over every thread, grows by no more than the tables
//! kept by object index can hold.

use std::sync::{Arc, Mutex};
use std::thread;

use super::core_rule::ipc::{ix, Msg, Queue, MSG_WORDS, OBJ_INDEX_BITS, RIGHT_SEND, RIGHT_SIGNAL};
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::{join, leave};
use super::core_rule::notice::{released, signal, wait};
use super::core_rule::objects::OBJECTS;
use super::core_rule::rendezvous::{give_up, poll, receive, send, Now, Polled};
use super::core_rule::sweep::sweep;
use super::core_rule::{Call, SlotRef, KIND_ENDPOINT, KIND_NOTIFICATION};
use crate::proofs::proofs_4::ipc_wipe::watch::live_bytes;

const WORKERS: u32 = 8;
const ROUNDS: usize = 12_500;
const WARM: usize = 200;
const WAYS: usize = 6;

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

/// Q sends and signals for every worker, from a thread of each; worker
/// `w`'s process P, its pid reused each round, has its endpoint at 1 and
/// its notification at 2, and Q holds a copy of each.
const Q: u32 = 1;
const KQ: usize = 0x51;
const EP: u32 = 1;
const NOTE: u32 = 2;

fn sender(w: u32) -> u32 {
    100 + w
}
fn p(w: u32) -> u32 {
    2 + w
}
fn pt(w: u32) -> u32 {
    200 + w
}
fn pkey(w: u32, n: usize) -> usize {
    0xF000_0000 + ((w as usize) << 24) + n
}
fn q_ep(w: u32) -> u32 {
    1 + 2 * w
}
fn q_note(w: u32) -> u32 {
    2 + 2 * w
}

fn msg(w: u32, n: usize) -> Msg {
    let mut words = [0; MSG_WORDS];
    words[0] = w as u64;
    words[1] = n as u64;
    Msg { words, len: 16 }
}

fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, Q, KQ, 1 << CLASS_IPC, 2 * WORKERS as usize + 2);
    for w in 0..WORKERS {
        join(&mut h, Q, KQ, sender(w));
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
        charged: (0..=p(WORKERS - 1)).map(|x| h.quota.of(x)).collect(),
        inside: h.waits.actor.iter().filter(|a| a.is_some()).count(),
        listed: h.waits.note.iter().map(Vec::len).sum(),
        via: h.waits.via.iter().filter(|v| v.is_some()).count(),
        queued: h.ipc.queues.iter().filter(|q| q.head.is_some()).count(),
        owed: h.ipc.reply_to.iter().filter(|r| r.is_some()).count(),
        kept: h.ipc.inbox.iter().filter(|m| m.is_some()).count(),
        members: h.members.iter().map(Vec::len).sum(),
    }
}

/// A copy of P's capability at `from` into Q's slot `to`, with `rights`.
fn hand(h: &mut Held, w: u32, from: u32, to: u32, rights: u16) {
    let mut k = h.tables[p(w) as usize].slots[from as usize].unwrap();
    k.rights = rights;
    k.parent = Some(SlotRef { pid: p(w), handle: from });
    h.tables[Q as usize].slots[to as usize] = Some(k);
    super::core_rule::links::rebuild(&mut h.tables);
}

/// P opens, makes its endpoint and notification, hands Q a copy of each,
/// and its thread starts the wait round `n` picks. The endpoint's object.
fn start(h: &mut Held, w: u32, n: usize) -> u64 {
    let (g, k, t) = (p(w), pkey(w, n), pt(w));
    open(h, g, k, 1 << CLASS_IPC, 8);
    join(h, g, k, t);
    let ep = make(h, g, k, KIND_ENDPOINT, EP).unwrap();
    make(h, g, k, KIND_NOTIFICATION, NOTE).unwrap();
    hand(h, w, EP, q_ep(w), RIGHT_SEND);
    hand(h, w, NOTE, q_note(w), RIGHT_SIGNAL);
    match n % WAYS {
        2 | 3 => assert_eq!(wait(h, g, k, t, NOTE, true).unwrap(), 0),
        _ => assert_eq!(receive(h, g, k, t, EP, 0).unwrap().now, Now::Wait),
    }
    ep
}

/// The middle of a round, under a later hold: what reaches the wait
/// before its time runs out.
fn middle(h: &mut Held, w: u32, n: usize) {
    let (g, k, t) = (p(w), pkey(w, n), pt(w));
    match n % WAYS {
        1 => {
            // The message lands; the waiter has not looked yet.
            let went = send(h, Q, KQ, sender(w), q_ep(w), msg(w, n), false, 0).unwrap();
            assert_eq!(went.now, Now::Done(None), "worker {w} round {n}: the message did not land");
        }
        3 => {
            let woken = signal(h, Q, KQ, sender(w), q_note(w), 1).unwrap();
            assert!(
                woken.contains(&t),
                "worker {w} round {n}: the signal woke {woken:?}, not the waiter"
            );
        }
        4 => {
            // The process dies under its thread's receive.
            assert!(!leave(h, g, k, t));
            assert!(leave(h, g, k, g), "worker {w} round {n}: P's table did not close");
            drop(released(h));
        }
        5 => {
            run(h, g, k, Call::Revoke { slot: EP }).unwrap();
            run(h, g, k, Call::Delete { slot: EP }).unwrap();
            let woken = released(h);
            assert!(
                woken.contains(&t),
                "worker {w} round {n}: the revoke woke {woken:?}, not the waiter"
            );
            assert_eq!(
                poll(h, g, k, t),
                Polled::Cancelled,
                "worker {w} round {n}: a revoked receive not cancelled"
            );
        }
        _ => {}
    }
}

/// The end of a round, under a later hold: the wait ends as calls ends it,
/// then P ends. What is left is checked.
fn end(h: &mut Held, w: u32, n: usize, ep: u64) {
    let (g, k, t) = (p(w), pkey(w, n), pt(w));
    match n % WAYS {
        0 => assert_eq!(give_up(h, g, k, t), Polled::Pending, "worker {w} round {n}: an empty receive found something"),
        1 => match give_up(h, g, k, t) {
            Polled::Done(Some(got)) => assert_eq!(got.d.msg, msg(w, n), "worker {w} round {n}: another message"),
            other => panic!("worker {w} round {n}: a message that landed before the time ran out was lost: {other:?}"),
        },
        2 => {
            // The time runs out with nothing pending: unlisted.
            assert_eq!(wait(h, g, k, t, NOTE, false).unwrap(), 0);
            h.waits.unlist(t);
        }
        3 => {
            assert_eq!(wait(h, g, k, t, NOTE, false).unwrap(), 1, "worker {w} round {n}: the signal's bits are gone");
            h.waits.unlist(t);
        }
        _ => assert!(h.waits.thread(t).is_none(), "worker {w} round {n}: an ended wait is still a call"),
    }
    let tu = t as usize;
    assert!(h.waits.actor[tu].is_none(), "worker {w} round {n}: the waiter is inside a call");
    assert!(
        h.waits.via.get(tu).map_or(true, Option::is_none),
        "worker {w} round {n}: the waiter is listed"
    );
    if n % 64 == 0 {
        assert!(
            h.waits.note.iter().all(|l| !l.contains(&t)),
            "worker {w} round {n}: the waiter is on a list"
        );
    }
    // The endpoint's queue, while its index still holds it: one freed by
    // a sweep may have come back as another worker's.
    let i = ix(ep);
    let live = h.objects.in_use(i) && (h.objects.gen[i] << OBJ_INDEX_BITS | i as u64) == ep;
    assert!(
        !live || h.ipc.queues[i].head.is_none(),
        "worker {w} round {n}: a thread is left queued"
    );
    assert!(h.ipc.inbox[tu].is_none(), "worker {w} round {n}: a message is kept for the waiter");
    if n % WAYS != 4 {
        assert!(!leave(h, g, k, t));
        assert!(leave(h, g, k, g), "worker {w} round {n}: P's table did not close");
        drop(released(h));
    }
    for s in [q_ep(w), q_note(w)] {
        let _ = run(h, Q, KQ, Call::Delete { slot: s });
    }
    assert!(
        h.waits.thread(sender(w)).is_none(),
        "worker {w} round {n}: Q's thread is inside a call"
    );
}

fn rounds(world: &Mutex<Held>, w: u32, from: usize, count: usize) {
    for n in from..from + count {
        let ep = start(&mut world.lock().unwrap(), w, n);
        thread::yield_now();
        middle(&mut world.lock().unwrap(), w, n);
        thread::yield_now();
        let mut h = world.lock().unwrap();
        end(&mut h, w, n, ep);
        if n % 2_500 == 0 {
            let bad = super::invariants::broken(&h);
            assert!(bad.is_empty(), "worker {w} round {n}: {bad:?}");
        }
    }
}

#[test]
fn timed_waits_ended_every_way_on_eight_threads_leave_nothing() {
    let mut h = world();
    for w in 0..WORKERS {
        for n in ROUNDS + 1..ROUNDS + 1 + WARM {
            let ep = start(&mut h, w, n);
            middle(&mut h, w, n);
            end(&mut h, w, n, ep);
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
    assert_eq!(after, before, "{} timed waits kept something", WORKERS as usize * ROUNDS);
    assert!(grown <= pool_bound(), "the heap grew {grown} bytes, past {}", pool_bound());
}
