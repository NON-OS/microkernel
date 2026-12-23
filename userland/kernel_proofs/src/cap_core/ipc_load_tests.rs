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

//! Endpoint calls on eight threads at once (core::rendezvous under the one
//! lock the kernel holds, each blocked thread asleep until a step names it
//! to wake, as capabilities::calls sleeps it): four threads of C send
//! numbered messages to S, three threads of S receive them, and the leader
//! of S closes the endpoint again and again (revokes the copy C holds,
//! deletes its own, makes a new one and hands C a copy). No message is
//! received twice; once all have stopped, each sent message was either
//! received once or refused to its sender, never both and never neither;
//! no thread whose call ended was left asleep without a wake; and the
//! state is whole at every close and at the end.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::core_rule::ipc::{Msg, MSG_WORDS, RIGHT_SEND};
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::notice::released;
use super::core_rule::rendezvous::{give_up, poll, receive, send, Now, Polled};
use super::core_rule::{Call, SlotRef, KIND_ENDPOINT};

const C: u32 = 1;
const KC: usize = 0xC2;
const S: u32 = 2;
const KS: usize = 0x52;
const SENDERS: u32 = 4;
const RECEIVERS: u32 = 3;
const CLOSES: usize = 300;
/// The endpoint: S's own at 1, the copy C sends through at 1.
const EP: u32 = 1;
const TIDS: usize = 300;

fn sender_tid(u: u32) -> u32 {
    100 + u
}

fn receiver_tid(j: u32) -> u32 {
    200 + j
}

/// The core, what became of each message, and who has been woken.
struct World {
    h: Held,
    /// Messages a sender learned were taken by a receiver.
    delivered: HashSet<u64>,
    /// Messages a sender learned were not.
    refused: HashSet<u64>,
    /// How often each message was received.
    got: HashMap<u64, u32>,
    /// A thread a step named to wake, not yet looked at its call again.
    woken: Vec<bool>,
    /// What went wrong, in the step it went wrong in.
    faults: Vec<String>,
}

impl World {
    fn wake(&mut self, t: Option<u32>) {
        if let Some(t) = t {
            self.woken[t as usize] = true;
        }
    }

    fn wake_all(&mut self, ts: Vec<u32>) {
        for t in ts {
            self.woken[t as usize] = true;
        }
    }

    fn received(&mut self, id: u64) {
        let n = self.got.entry(id).or_insert(0);
        *n += 1;
        if *n > 1 {
            self.faults.push(format!("message {id:#x} received {n} times"));
        }
    }
}

fn msg(id: u64) -> Msg {
    let mut words = [0; MSG_WORDS];
    words[0] = id;
    Msg { words, len: 8 }
}

/// A new endpoint at S's slot 1, and a copy derived from it, to send
/// through, at C's slot 1.
fn hand_out(h: &mut Held) {
    make(h, S, KS, KIND_ENDPOINT, EP).unwrap();
    let mut ep = h.tables[S as usize].slots[EP as usize].unwrap();
    ep.rights = RIGHT_SEND;
    ep.parent = Some(SlotRef { pid: S, handle: EP });
    h.tables[C as usize].slots[EP as usize] = Some(ep);
    super::core_rule::links::rebuild(&mut h.tables);
}

fn world() -> World {
    let mut h = Held::new(0, 0);
    open(&mut h, C, KC, 1 << CLASS_IPC, 16);
    open(&mut h, S, KS, 1 << CLASS_IPC, 16);
    for u in 0..SENDERS {
        join(&mut h, C, KC, sender_tid(u));
    }
    for j in 0..RECEIVERS {
        join(&mut h, S, KS, receiver_tid(j));
    }
    hand_out(&mut h);
    World {
        h,
        delivered: HashSet::new(),
        refused: HashSet::new(),
        got: HashMap::new(),
        woken: vec![false; TIDS],
        faults: Vec::new(),
    }
}

/// A blocked thread looks at its call: only once woken, or at the end
/// (`last`), when it gives up. A call found ended without a wake is a lost
/// wake. None while it is still pending.
fn look(w: &mut World, group: u32, key: usize, tid: u32, last: bool) -> Option<Polled> {
    let woken = std::mem::take(&mut w.woken[tid as usize]);
    if !woken && !last {
        return None;
    }
    let p = poll(&mut w.h, group, key, tid);
    if !woken && p != Polled::Pending {
        w.faults.push(format!("thread {tid}: its call ended ({p:?}) and no one woke it"));
    }
    match p {
        Polled::Pending if last => Some(give_up(&mut w.h, group, key, tid)),
        Polled::Pending => None,
        p => Some(p),
    }
}

/// One turn of sender u; `pending` is the message it is blocked sending.
fn sender(w: &mut World, u: u32, n: &mut u64, pending: &mut Option<u64>, last: bool) {
    let tid = sender_tid(u);
    if let Some(id) = *pending {
        match look(w, C, KC, tid, last) {
            None => return,
            Some(Polled::Done(_)) => w.delivered.insert(id),
            Some(_) => w.refused.insert(id),
        };
        *pending = None;
    }
    if last {
        return;
    }
    let id = (u64::from(u) << 32) | *n;
    *n += 1;
    match send(&mut w.h, C, KC, tid, EP, msg(id), false, 0) {
        Ok(went) => {
            w.wake(went.wake);
            match went.now {
                Now::Done(_) => drop(w.delivered.insert(id)),
                Now::Wait => *pending = Some(id),
            }
        }
        Err(_) => drop(w.refused.insert(id)),
    }
}

/// One turn of receiver j; `waiting` is whether it is blocked receiving.
fn receiver(w: &mut World, j: u32, waiting: &mut bool, last: bool) {
    let tid = receiver_tid(j);
    if *waiting {
        match look(w, S, KS, tid, last) {
            None => return,
            Some(Polled::Done(Some(g))) => w.received(g.d.msg.words[0]),
            Some(_) => {}
        }
        *waiting = false;
    }
    if last {
        return;
    }
    // A refused receive (the endpoint closed) has nothing to account for.
    if let Ok(went) = receive(&mut w.h, S, KS, tid, EP, 0) {
        w.wake(went.wake);
        match went.now {
            Now::Done(Some(g)) => w.received(g.d.msg.words[0]),
            Now::Done(None) => w.faults.push(format!("receiver {tid} got no message")),
            Now::Wait => *waiting = true,
        }
    }
}

/// Whether a sender or receiver is blocked in a call: what a close races.
fn blocked(h: &Held) -> bool {
    let tids = (0..SENDERS).map(sender_tid).chain((0..RECEIVERS).map(receiver_tid));
    tids.into_iter().any(|t| h.waits.thread(t).is_some())
}

/// Close the endpoint and open a new one, waking whom each step releases.
fn close(w: &mut World, r: usize) {
    run(&mut w.h, S, KS, Call::Revoke { slot: EP }).unwrap();
    let woken = released(&mut w.h);
    w.wake_all(woken);
    run(&mut w.h, S, KS, Call::Delete { slot: EP }).unwrap();
    let woken = released(&mut w.h);
    w.wake_all(woken);
    assert!(w.h.tables[C as usize].slots[EP as usize].is_none(), "close {r}: C kept its copy");
    let bad = super::invariants::broken(&w.h);
    assert!(bad.is_empty(), "close {r}: {bad:?}");
    hand_out(&mut w.h);
}

#[test]
fn endpoint_calls_on_eight_threads_lose_no_message_and_no_wake() {
    let world = Arc::new(Mutex::new(world()));
    let stop = Arc::new(AtomicBool::new(false));
    let mut threads = Vec::new();
    for u in 0..SENDERS {
        let (w, st) = (Arc::clone(&world), Arc::clone(&stop));
        threads.push(thread::spawn(move || {
            let (mut n, mut pending) = (0, None);
            while !st.load(Ordering::Relaxed) {
                sender(&mut w.lock().unwrap(), u, &mut n, &mut pending, false);
            }
            sender(&mut w.lock().unwrap(), u, &mut n, &mut pending, true);
        }));
    }
    for j in 0..RECEIVERS {
        let (w, st) = (Arc::clone(&world), Arc::clone(&stop));
        threads.push(thread::spawn(move || {
            let mut waiting = false;
            while !st.load(Ordering::Relaxed) {
                receiver(&mut w.lock().unwrap(), j, &mut waiting, false);
            }
            receiver(&mut w.lock().unwrap(), j, &mut waiting, true);
        }));
    }
    let closed = Arc::new(AtomicUsize::new(0));
    let busy = Arc::new(AtomicUsize::new(0));
    {
        let (w, c, b) = (Arc::clone(&world), Arc::clone(&closed), Arc::clone(&busy));
        threads.push(thread::spawn(move || {
            for r in 0..CLOSES {
                thread::sleep(Duration::from_micros(300));
                let until = Instant::now() + Duration::from_millis(50);
                while !blocked(&w.lock().unwrap().h) && Instant::now() < until {
                    thread::yield_now();
                }
                let mut g = w.lock().unwrap();
                b.fetch_add(usize::from(blocked(&g.h)), Ordering::Relaxed);
                close(&mut g, r);
                c.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }
    assert_eq!(threads.len(), 8);
    while closed.load(Ordering::Relaxed) < CLOSES {
        thread::sleep(Duration::from_millis(5));
    }
    stop.store(true, Ordering::Relaxed);
    for t in threads {
        t.join().unwrap();
    }
    let w = world.lock().unwrap();
    assert!(w.faults.is_empty(), "{:?}", w.faults);
    let both: Vec<_> = w.delivered.intersection(&w.refused).collect();
    assert!(both.is_empty(), "messages both delivered and refused: {both:x?}");
    for id in &w.delivered {
        assert_eq!(
            w.got.get(id),
            Some(&1),
            "message {id:#x} delivered, received {:?}",
            w.got.get(id)
        );
    }
    for id in &w.refused {
        assert_eq!(w.got.get(id), None, "message {id:#x} refused, yet received");
    }
    for id in w.got.keys() {
        assert!(w.delivered.contains(id), "message {id:#x} received, its sender never told");
    }
    let bad = super::invariants::broken(&w.h);
    assert!(bad.is_empty(), "{bad:?}");
    let busy = busy.load(Ordering::Relaxed);
    assert!(busy >= CLOSES * 5 / 6, "only {busy} of {CLOSES} closes found a thread blocked");
    assert!(w.delivered.len() >= CLOSES, "only {} messages delivered", w.delivered.len());
    assert!(!w.refused.is_empty(), "no close refused a message");
}
