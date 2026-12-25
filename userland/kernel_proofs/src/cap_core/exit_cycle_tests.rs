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

//! A process that holds much dies, a thousand times over, on one thread and
//! on eight that share the one lock, and leaves nothing (member::leave as
//! the kernel ends a process, thread by thread, then notice::released).
//! Each cycle a process D opens with three threads; holds a Send and Grant
//! copy of the endpoint of a server A that outlives it; makes two endpoints
//! and two notifications; mints and copies its own; hands one of its
//! endpoints to A over the endpoint; has a call taken by A, which owes the
//! answer, a thread listed on its notification, and its leader waiting to
//! receive; and A sends to it through what it was handed. Then D dies. A's
//! answer is refused, its send ends only as its thread gives up, and A
//! deletes what D handed it. Past a sweep, the handles held, the objects in
//! use, each process's count of objects, the threads inside a call, queued
//! or listed, the replies owed, the messages kept, the members and the links
//! are what they were before the thousand, and so is every byte of the heap.
//! A make takes a new object index until the pool has given out every one,
//! and the tables kept by index grow with it; the cycles before the
//! thousand run until they have, and a thousand more, so the thousand grow
//! none. The one thing
//! the heap may gain is the room the list of waiters of a notification
//! keeps once a thread was listed on it, which stays with its index for
//! the next notification there (d24eead3e3 bounds it): the bytes grown
//! must be exactly that room, gained.

use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::thread;

use super::core_rule::ipc::{Msg, RIGHT_GRANT, RIGHT_SEND};
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::{join, leave};
use super::core_rule::notice::{released, wait};
use super::core_rule::objects::OBJECTS;
use super::core_rule::rendezvous::{give_up, poll, receive, reply, send, Now, Polled};
use super::core_rule::sweep::sweep;
use super::core_rule::{Call, Pid, SlotRef, KIND_ENDPOINT, KIND_NOTIFICATION};
use crate::proofs::proofs_4::ipc_wipe::watch::live_bytes;

const CYCLES: usize = 1_000;
const IPC: u64 = 1 << CLASS_IPC;
/// A's endpoint, and where what D hands it lands.
const EP: u32 = 1;
const LAND: u32 = 10;

/// Worker `w`'s server A, its threads (one receives what D hands it, one
/// takes D's call, one sends to D), and its process D with two threads.
fn a(w: u32) -> Pid {
    10 + w
}
fn ka(w: u32) -> usize {
    0xA000 + w as usize
}
fn ta(w: u32, i: u32) -> Pid {
    100 + 10 * w + i
}
fn d(w: u32) -> Pid {
    30 + w
}
fn kd(w: u32, n: usize) -> usize {
    0xD000_0000 + ((w as usize) << 20) + n
}
fn td(w: u32, i: u32) -> Pid {
    200 + 10 * w + i
}

fn world(workers: u32) -> Held {
    let mut h = Held::new(0, 0);
    for w in 0..workers {
        open(&mut h, a(w), ka(w), IPC, 32);
        (0..3).for_each(|i| join(&mut h, a(w), ka(w), ta(w, i)));
        make(&mut h, a(w), ka(w), KIND_ENDPOINT, EP).unwrap();
    }
    h
}

/// One life of D: it opens, takes all it holds, is killed, and A tidies up.
fn cycle(h: &mut Held, w: u32, n: usize) {
    let (p, k, a, ka) = (d(w), kd(w, n), a(w), ka(w));
    let at = |what: &str| format!("worker {w} cycle {n}: {what}");
    open(h, p, k, IPC, 16);
    (0..2).for_each(|i| join(h, p, k, td(w, i)));
    let mut cap = h.tables[a as usize].slots[EP as usize].unwrap();
    cap.rights = RIGHT_SEND | RIGHT_GRANT;
    cap.parent = Some(SlotRef { pid: a, handle: EP });
    h.tables[p as usize].slots[1] = Some(cap);
    super::core_rule::links::rebuild(&mut h.tables);
    for (kind, slot) in [(KIND_ENDPOINT, 2), (KIND_ENDPOINT, 3), (KIND_NOTIFICATION, 4)] {
        make(h, p, k, kind, slot).unwrap();
    }
    make(h, p, k, KIND_NOTIFICATION, 5).unwrap();
    let mint = Call::Mint { src: 2, dst: 6, rights: RIGHT_SEND, badge: n as u64 + 1 };
    run(h, p, k, mint).unwrap();
    let all = h.tables[p as usize].slots[4].unwrap().rights;
    run(h, p, k, Call::Copy { src: 4, dst: 7, rights: all }).unwrap();
    // D hands A its endpoint at 2.
    assert_eq!(receive(h, a, ka, ta(w, 0), EP, LAND).unwrap().now, Now::Wait);
    assert_eq!(send(h, p, k, td(w, 0), 1, Msg::EMPTY, false, 2).unwrap().now, Now::Done(None));
    let Polled::Done(Some(got)) = poll(h, a, ka, ta(w, 0)) else {
        panic!("{}", at("nothing landed"))
    };
    assert_eq!(got.landed, LAND, "{}", at("landed elsewhere"));
    // A takes D's call and owes the answer; D waits on its own; A sends to D.
    assert_eq!(send(h, p, k, td(w, 0), 1, Msg::EMPTY, true, 0).unwrap().now, Now::Wait);
    assert!(matches!(receive(h, a, ka, ta(w, 1), EP, 0).unwrap().now, Now::Done(Some(_))));
    assert_eq!(wait(h, p, k, td(w, 1), 4, true).unwrap(), 0);
    assert_eq!(receive(h, p, k, p, 3, 0).unwrap().now, Now::Wait);
    assert_eq!(send(h, a, ka, ta(w, 2), LAND, Msg::EMPTY, false, 0).unwrap().now, Now::Wait);
    // D dies, its threads first, then its leader, which closes its table.
    for i in 0..2 {
        let t = td(w, i);
        assert!(!leave(h, p, k, t), "{}", at("closed early"));
        // A thread that has left is inside no call and listed for no
        // signal, though its process lives on until the leader leaves.
        assert!(
            h.waits.actor[t as usize].is_none(),
            "{}",
            at("a thread that left is inside a call")
        );
        assert!(h.waits.via[t as usize].is_none(), "{}", at("a thread that left is listed"));
    }
    assert!(leave(h, p, k, p), "{}", at("the table did not close"));
    drop(released(h));
    assert!(reply(h, a, ka, ta(w, 1), Msg::EMPTY).is_err(), "{}", at("a reply reached it dead"));
    assert_eq!(give_up(h, a, ka, ta(w, 2)), Polled::Pending, "{}", at("A's send ended"));
    run(h, a, ka, Call::Delete { slot: LAND }).unwrap();
    assert!(h.tables[p as usize].slots.iter().all(Option::is_none), "{}", at("a handle is left"));
    assert!(h.members[p as usize].is_empty(), "{}", at("a member is left"));
}

#[derive(Debug, PartialEq)]
struct Count {
    handles: usize,
    objects: usize,
    charged: [u32; 64],
    inside: usize,
    listed: usize,
    via: usize,
    queued: usize,
    owed: usize,
    kept: usize,
    members: usize,
    links: usize,
}

fn count(h: &mut Held) -> Count {
    sweep(&mut h.objects, &h.tables, &mut h.ipc, &mut h.notes, &h.waits.note, &mut h.quota);
    Count {
        handles: h.tables.iter().map(|t| t.slots.iter().filter(|s| s.is_some()).count()).sum(),
        objects: h.objects.used.iter().filter(|&&u| u).count(),
        charged: core::array::from_fn(|p| h.quota.of(p as Pid)),
        inside: h.waits.actor.iter().filter(|a| a.is_some()).count(),
        listed: h.waits.note.iter().map(Vec::len).sum(),
        via: h.waits.via.iter().filter(|v| v.is_some()).count(),
        queued: h.ipc.queues.iter().filter(|q| q.head.is_some()).count(),
        owed: h.ipc.reply_to.iter().filter(|r| r.is_some()).count(),
        kept: h.ipc.inbox.iter().filter(|m| m.is_some()).count(),
        members: h.members.iter().map(Vec::len).sum(),
        links: h
            .tables
            .iter()
            .map(|t| t.links.iter().filter(|l| **l != Default::default()).count())
            .sum(),
    }
}

/// Whether the pool has given out every object index, so no table kept
/// by index grows again.
fn grown(h: &Held) -> bool {
    h.objects.used.len() >= OBJECTS
}

/// The bytes the lists of waiters keep, emptied or not.
fn listing_room(h: &Held) -> i64 {
    let items: usize = h.waits.note.iter().map(Vec::capacity).sum();
    (items * std::mem::size_of::<Pid>()) as i64
}

fn cycles(world: &Mutex<Held>, w: u32, from: usize, to: usize) {
    for n in from..to {
        let mut h = world.lock().unwrap();
        if to == usize::MAX && grown(&h) {
            return;
        }
        cycle(&mut h, w, n);
        if n % 250 == 0 {
            let bad = super::invariants::broken(&h);
            assert!(bad.is_empty(), "worker {w} cycle {n}: {bad:?}");
        }
        drop(h);
        thread::yield_now();
    }
}

/// Wait until `ready`; a thread that failed poisons the lock of the world,
/// and every other fails then rather than wait on forever.
fn until(world: &Mutex<Held>, ready: impl Fn() -> bool) {
    while !ready() {
        assert!(!world.is_poisoned(), "a thread failed");
        thread::yield_now();
    }
}

/// The counts, the room the lists of waiters keep and the bytes the
/// main thread holds, taken while every worker waits.
fn taken(world: &Mutex<Held>) -> (Count, i64, i64) {
    let mut h = world.lock().unwrap();
    let c = count(&mut h);
    let room = listing_room(&h);
    drop(h);
    (c, room, live_bytes())
}

/// `workers` threads each run cycles until the pool has given out every
/// index, and a hundred more, then two runs of CYCLES. Across each run the
/// counts are what they were; across the second, the bytes all threads
/// hold, summed, grow by exactly the room the lists of waiters gained.
fn on_threads(workers: u32) {
    let world = Arc::new(Mutex::new(world(workers)));
    // Workers at each meeting, and the meetings the main thread let past.
    let (arrived, passed) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let threads: Vec<_> = (0..workers)
        .map(|w| {
            let (world, arrived, passed) = (world.clone(), arrived.clone(), passed.clone());
            thread::spawn(move || {
                cycles(&world, w, 0, usize::MAX);
                cycles(&world, w, 1 << 18, (1 << 18) + 100);
                let mut grown = [0i64; 2];
                for (run, g) in grown.iter_mut().enumerate() {
                    arrived.fetch_add(1, SeqCst);
                    until(&world, || passed.load(SeqCst) > run);
                    let bytes = live_bytes();
                    // Past every key the cycles before used.
                    let from = (1 << 19) + run * CYCLES;
                    cycles(&world, w, from, from + CYCLES);
                    *g = live_bytes() - bytes;
                }
                arrived.fetch_add(1, SeqCst);
                grown
            })
        })
        .collect();
    let mut at = Vec::new();
    for meeting in 0..3 {
        until(&world, || arrived.load(SeqCst) == workers as usize * (meeting + 1));
        at.push(taken(&world));
        passed.store(meeting + 1, SeqCst);
    }
    assert!(grown(&world.lock().unwrap()), "the pool did not give out every index");
    let by_thread: Vec<[i64; 2]> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    let mut rest = [0i64; 2];
    for run in 0..2 {
        let (before, room, bytes) = (&at[run].0, at[run].1, at[run].2);
        let (after, room_after, bytes_after) = (&at[run + 1].0, at[run + 1].1, at[run + 1].2);
        let deaths = CYCLES * workers as usize;
        assert_eq!(after, before, "{workers} threads, run {run}: {deaths} deaths kept something");
        let grown: i64 = by_thread.iter().map(|g| g[run]).sum::<i64>() + bytes_after - bytes;
        rest[run] = grown - (room_after - room);
    }
    // The first run is where what settles once the pool is given out
    // settles; over the second every byte grown is room the lists gained.
    assert_eq!(
        rest[1],
        0,
        "{workers} threads: {} deaths grew the heap {} bytes besides the lists of waiters",
        CYCLES * workers as usize,
        rest[1]
    );
}

#[test]
fn a_thousand_deaths_holding_much_on_one_thread_leave_nothing() {
    on_threads(1);
}

#[test]
fn a_thousand_deaths_holding_much_on_eight_threads_leave_nothing() {
    on_threads(8);
}
