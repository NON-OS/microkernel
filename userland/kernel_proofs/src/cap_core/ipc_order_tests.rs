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

//! The order an endpoint keeps (core::rendezvous under the one lock the
//! kernel holds): eight threads of C each send 2,000 numbered messages
//! to S, two threads of S take them. Every send that finds no receiver
//! waiting blocks with a ticket drawn in the same locked step, and every
//! take from the queue must be of the lowest ticket still waiting: the
//! sender waiting longest, whichever thread takes it. Each sender's
//! messages arrive in the order it sent them, none lost and none twice.
//! The queue holds the senders, not their messages: a thread has one
//! call at a time, so the queue is never longer than the threads blocked
//! on it, and a second call by a blocked thread is refused (Busy, EBUSY),
//! as is a capability sent with no receiver waiting to take it
//! (NoReceiver, EAGAIN), each changing nothing.

use std::sync::{Arc, Mutex};
use std::thread;

use super::core_rule::ipc::{IpcError, Msg, MSG_WORDS, RIGHT_GRANT, RIGHT_SEND};
use super::core_rule::life::{open, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::rendezvous::{give_up, poll, receive, send, Now, Polled};
use super::core_rule::waits::Refused;
use super::core_rule::{SlotRef, KIND_ENDPOINT, KIND_NOTIFICATION};

const C: u32 = 1;
const KC: usize = 0xC1;
const S: u32 = 2;
const KS: usize = 0x52;
const SENDERS: u32 = 8;
const RECEIVERS: u32 = 2;
const EACH: u64 = 2_000;
/// C: its copy of S's endpoint at 1 (send and grant), a notification of
/// its own at 2. S: its endpoint at 1.
const EP: u32 = 1;
const NOTE: u32 = 2;

fn sender(u: u32) -> u32 {
    100 + u
}
fn receiver(j: u32) -> u32 {
    200 + j
}

fn msg(u: u32, seq: u64) -> Msg {
    let mut words = [0; MSG_WORDS];
    words[0] = u as u64;
    words[1] = seq;
    Msg { words, len: 16 }
}

fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, C, KC, 1 << CLASS_IPC, 8);
    open(&mut h, S, KS, 1 << CLASS_IPC, 8);
    for u in 0..SENDERS {
        join(&mut h, C, KC, sender(u));
    }
    join(&mut h, C, KC, 150);
    for j in 0..RECEIVERS {
        join(&mut h, S, KS, receiver(j));
    }
    make(&mut h, S, KS, KIND_ENDPOINT, EP).unwrap();
    let mut ep = h.tables[S as usize].slots[EP as usize].unwrap();
    ep.rights = RIGHT_SEND | RIGHT_GRANT;
    ep.parent = Some(SlotRef { pid: S, handle: EP });
    h.tables[C as usize].slots[EP as usize] = Some(ep);
    super::core_rule::links::rebuild(&mut h.tables);
    make(&mut h, C, KC, KIND_NOTIFICATION, NOTE).unwrap();
    h
}

/// The senders blocked on the endpoint, head first.
fn queued(h: &Held) -> Vec<u32> {
    let ep = h.tables[S as usize].slots[EP as usize].unwrap().object;
    let mut out = Vec::new();
    let mut at = h.ipc.queues[super::core_rule::ipc::ix(ep)].head;
    while let Some(p) = at {
        out.push(p);
        at = h.ipc.next[p as usize];
    }
    out
}

struct World {
    h: Held,
    next_ticket: u64,
    /// The ticket of each sender's message waiting on the queue.
    waiting: [Option<u64>; SENDERS as usize],
    /// The number of the last message of each sender taken.
    last: [Option<u64>; SENDERS as usize],
    taken: u64,
    from_queue: u64,
    /// What a send handed each receiver waiting, taken in that step: what
    /// the receiver's poll must give it.
    handed: [Option<Msg>; RECEIVERS as usize],
    faults: Vec<String>,
}

impl World {
    /// A message taken by a receiver: the next of its sender, and, taken
    /// from the queue, the lowest ticket waiting.
    fn took(&mut self, m: Msg, queued: bool) {
        let (u, seq) = (m.words[0] as usize, m.words[1]);
        let want = self.last[u].map_or(0, |s| s + 1);
        if seq != want {
            self.faults.push(format!("sender {u}: took message {seq}, the next is {want}"));
        }
        self.last[u] = Some(seq);
        self.taken += 1;
        if queued {
            self.from_queue += 1;
            let low = self.waiting.iter().flatten().min().copied();
            match self.waiting[u].take() {
                Some(t) if Some(t) == low => {}
                t => self
                    .faults
                    .push(format!("took sender {u}'s ticket {t:?}, the oldest waiting is {low:?}")),
            }
        }
    }
}

fn send_all(w: &Mutex<World>, u: u32) {
    let tid = sender(u);
    for seq in 0..EACH {
        {
            let mut g = w.lock().unwrap();
            let went = send(&mut g.h, C, KC, tid, EP, msg(u, seq), false, 0).unwrap();
            if let Now::Done(_) = went.now {
                // Delivered in this step to a receiver already waiting:
                // taken now, in the order of every take.
                g.took(msg(u, seq), false);
                let r = went.wake.and_then(|t| (0..RECEIVERS).find(|&j| receiver(j) == t));
                match r {
                    Some(j) => g.handed[j as usize] = Some(msg(u, seq)),
                    None => g.faults.push(format!("sender {u}: delivered to no receiver")),
                }
            }
            if went.now == Now::Wait {
                let t = g.next_ticket;
                g.next_ticket += 1;
                g.waiting[u as usize] = Some(t);
                // Blocked, it may make no other call; the queue holds no
                // more than the threads on it.
                let again = send(&mut g.h, C, KC, tid, EP, msg(u, seq + 1), false, 0);
                if again.map(|w| w.now) != Err(Refused::Busy) {
                    g.faults.push(format!(
                        "sender {u}: a second send while blocked was not refused Busy"
                    ));
                }
                if queued(&g.h).len() > SENDERS as usize {
                    g.faults.push("the queue is longer than its senders".to_string());
                }
            } else {
                continue;
            }
        }
        loop {
            let done = matches!(poll(&mut w.lock().unwrap().h, C, KC, tid), Polled::Done(_));
            if done {
                break;
            }
            thread::yield_now();
        }
    }
}

fn take_all(w: &Mutex<World>, j: u32) {
    let tid = receiver(j);
    let total = u64::from(SENDERS) * EACH;
    loop {
        let blocked = {
            let mut g = w.lock().unwrap();
            if g.taken >= total {
                return;
            }
            let went = receive(&mut g.h, S, KS, tid, EP, 0).unwrap();
            match went.now {
                Now::Done(Some(got)) => {
                    g.took(got.d.msg, true);
                    false
                }
                Now::Done(None) => {
                    g.faults.push(format!("receiver {j} took no message"));
                    false
                }
                Now::Wait => true,
            }
        };
        if blocked {
            loop {
                let mut g = w.lock().unwrap();
                match poll(&mut g.h, S, KS, tid) {
                    Polled::Done(Some(got)) => {
                        if g.handed[j as usize].take() != Some(got.d.msg) {
                            g.faults.push(format!("receiver {j} got a message no send handed it"));
                        }
                        break;
                    }
                    Polled::Pending if g.taken >= total => {
                        give_up(&mut g.h, S, KS, tid);
                        return;
                    }
                    Polled::Pending => {}
                    p => {
                        g.faults.push(format!("receiver {j}: its receive ended {p:?}"));
                        break;
                    }
                }
                drop(g);
                thread::yield_now();
            }
        }
    }
}

#[test]
fn eight_senders_are_taken_in_the_order_they_waited_and_lose_nothing() {
    let w = Arc::new(Mutex::new(World {
        h: world(),
        next_ticket: 0,
        waiting: [None; SENDERS as usize],
        last: [None; SENDERS as usize],
        taken: 0,
        from_queue: 0,
        handed: [None; RECEIVERS as usize],
        faults: Vec::new(),
    }));
    let mut threads = Vec::new();
    for u in 0..SENDERS {
        let w = Arc::clone(&w);
        threads.push(thread::spawn(move || send_all(&w, u)));
    }
    for j in 0..RECEIVERS {
        let w = Arc::clone(&w);
        threads.push(thread::spawn(move || take_all(&w, j)));
    }
    for t in threads {
        t.join().unwrap();
    }
    let g = w.lock().unwrap();
    assert!(
        g.faults.is_empty(),
        "{} faults, the first: {:?}",
        g.faults.len(),
        &g.faults[..g.faults.len().min(5)]
    );
    assert_eq!(g.taken, u64::from(SENDERS) * EACH, "messages lost");
    for u in 0..SENDERS as usize {
        assert_eq!(g.last[u], Some(EACH - 1), "sender {u}'s last message");
    }
    assert!(g.from_queue > 0, "no message waited on the queue");
    assert!(queued(&g.h).is_empty(), "a thread is left on the queue");
    let bad = super::invariants::broken(&g.h);
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn a_queue_holds_its_senders_in_order_and_refuses_what_it_cannot_hold() {
    let mut h = world();
    // Every sender blocks, none receiving: the queue is the senders, in
    // the order they came.
    for u in 0..SENDERS {
        assert_eq!(send(&mut h, C, KC, sender(u), EP, msg(u, 0), false, 0).unwrap().now, Now::Wait);
    }
    let order: Vec<u32> = (0..SENDERS).map(sender).collect();
    assert_eq!(queued(&h), order);
    // A second call by a blocked thread: Busy, nothing changed.
    for u in 0..SENDERS {
        let was = format!("{:?} {:?} {:?}", h.ipc.th, h.ipc.queues, h.ipc.next);
        assert_eq!(
            send(&mut h, C, KC, sender(u), EP, msg(u, 1), false, 0).map(|w| w.now),
            Err(Refused::Busy)
        );
        assert_eq!(
            format!("{:?} {:?} {:?}", h.ipc.th, h.ipc.queues, h.ipc.next),
            was,
            "a refused send changed the queue"
        );
    }
    // A capability sent with no receiver waiting: NoReceiver, nothing
    // changed, the sender free to call again.
    let was = format!(
        "{:?} {:?} {:?} {:?}",
        h.ipc.th, h.ipc.queues, h.ipc.next, h.tables[S as usize].slots
    );
    assert_eq!(
        send(&mut h, C, KC, 150, EP, msg(9, 0), false, NOTE).map(|w| w.now),
        Err(Refused::Ipc(IpcError::NoReceiver))
    );
    assert_eq!(
        format!(
            "{:?} {:?} {:?} {:?}",
            h.ipc.th, h.ipc.queues, h.ipc.next, h.tables[S as usize].slots
        ),
        was
    );
    assert!(h.waits.thread(150).is_none(), "a refused send left its thread inside a call");
    // The receivers take the senders in the order they waited.
    for u in 0..SENDERS {
        let got = receive(&mut h, S, KS, receiver(u % RECEIVERS), EP, 0).unwrap();
        match got.now {
            Now::Done(Some(g)) => assert_eq!(g.d.msg, msg(u, 0), "take {u}"),
            other => panic!("take {u}: {other:?}"),
        }
        assert!(
            matches!(poll(&mut h, C, KC, sender(u)), Polled::Done(None)),
            "sender {u} not told"
        );
    }
    assert!(queued(&h).is_empty());
    assert!(super::invariants::broken(&h).is_empty());
}
