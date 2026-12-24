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

//! A revoke while calls through the capability are in flight, on eight
//! threads (core::rendezvous and core::revoke under the one lock the kernel
//! holds, each blocked thread asleep until a step names it to wake): four
//! threads of C call S through a copy of S's endpoint, three threads of S
//! answer, and the leader of S revokes the endpoint, deletes it and makes a
//! new one again and again; the pool reuses the index of a freed endpoint
//! for a new one. Each request names the endpoint it was sent through. A
//! call only ever reaches the endpoint it was sent through, never a new one
//! made on the index of one freed under it; it ends once, answered by that
//! endpoint's server or cancelled; every thread whose call ended was woken
//! by the step that ended it; and the state is whole at every revoke and at
//! the end.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::core_rule::ipc::{ix, Msg, TState, MSG_WORDS, RIGHT_SEND};
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::notice::released;
use super::core_rule::rendezvous::{give_up, poll, receive, reply, send, Now, Polled};
use super::core_rule::{Call, SlotRef, KIND_ENDPOINT};

const C: u32 = 1;
const KC: usize = 0xC4;
const S: u32 = 2;
const KS: usize = 0x54;
const REVOKES: usize = 300;
/// The endpoint: S's own at 1, the copy C calls through at 1.
const EP: u32 = 1;
const CALLERS: [u32; 4] = [100, 101, 102, 103];
const SERVERS: [u32; 3] = [200, 201, 202];
const TIDS: usize = 300;

struct World {
    h: Held,
    answered: HashSet<u64>,
    cancelled: HashSet<u64>,
    replied: HashSet<u64>,
    /// The endpoints made so far, to tell a reused index from its first use.
    made: HashSet<u64>,
    woken: Vec<bool>,
    faults: Vec<String>,
}

impl World {
    fn wake(&mut self, ts: impl IntoIterator<Item = u32>) {
        for t in ts {
            self.woken[t as usize] = true;
        }
    }

    /// The endpoint the capability at `pid` slot 1 names.
    fn endpoint(&self, pid: u32) -> Option<u64> {
        self.h.tables[pid as usize].slots[EP as usize].map(|k| k.object)
    }
}

/// A request or answer: its number and the endpoint it went through.
fn msg(id: u64, object: u64) -> Msg {
    let mut words = [0; MSG_WORDS];
    (words[0], words[1]) = (id, object);
    Msg { words, len: 16 }
}

/// A new endpoint in S, and a copy of it in C to call through.
fn hand_out(w: &mut World) {
    let id = make(&mut w.h, S, KS, KIND_ENDPOINT, EP).unwrap();
    w.made.insert(id);
    let mut ep = w.h.tables[S as usize].slots[EP as usize].unwrap();
    ep.rights = RIGHT_SEND;
    ep.parent = Some(SlotRef { pid: S, handle: EP });
    w.h.tables[C as usize].slots[EP as usize] = Some(ep);
    super::core_rule::links::rebuild(&mut w.h.tables);
}

fn world() -> World {
    let mut h = Held::new(0, 0);
    open(&mut h, C, KC, 1 << CLASS_IPC, 16);
    open(&mut h, S, KS, 1 << CLASS_IPC, 16);
    for t in CALLERS {
        join(&mut h, C, KC, t);
    }
    for t in SERVERS {
        join(&mut h, S, KS, t);
    }
    let mut w = World {
        h,
        answered: HashSet::new(),
        cancelled: HashSet::new(),
        replied: HashSet::new(),
        made: HashSet::new(),
        woken: vec![false; TIDS],
        faults: Vec::new(),
    };
    hand_out(&mut w);
    w
}

/// After every step: a thread whose call has ended was named to wake by
/// the step that ended it (a revoke wakes every such thread, as the
/// kernel's recheck does, so this is looked at at once).
fn settled(w: &mut World, step: &str) {
    for t in CALLERS.into_iter().chain(SERVERS) {
        let ended = w.h.waits.thread(t).is_some() && w.h.ipc.th[t as usize] == TState::Running;
        if ended && !w.woken[t as usize] {
            w.faults.push(format!("thread {t}: {step} ended its call and did not wake it"));
        }
    }
}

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

/// One turn of a caller; `pending` is the request it waits on an answer
/// to, and the endpoint it called through.
fn caller(w: &mut World, tid: u32, n: &mut u64, pending: &mut Option<(u64, u64)>, last: bool) {
    if let Some((id, object)) = *pending {
        match look(w, C, KC, tid, last) {
            None => return,
            Some(Polled::Done(Some(g))) if g.d.msg.words[..2] == [id, object] => {
                w.answered.insert(id);
            }
            Some(Polled::Done(got)) => {
                w.faults.push(format!("call {id:#x} through {object:#x} answered with {got:?}"))
            }
            Some(_) => drop(w.cancelled.insert(id)),
        }
        *pending = None;
    }
    if last {
        return;
    }
    let id = (u64::from(tid) << 32) | *n;
    *n += 1;
    let Some(object) = w.endpoint(C) else { return };
    match send(&mut w.h, C, KC, tid, EP, msg(id, object), true, 0) {
        Ok(went) => {
            w.wake(went.wake);
            match went.now {
                Now::Wait => *pending = Some((id, object)),
                Now::Done(d) => w.faults.push(format!("call {id:#x} done at once: {d:?}")),
            }
        }
        Err(_) => drop(w.cancelled.insert(id)),
    }
}

/// Answer a request taken through `through`: it must have been sent to
/// that endpoint and no other.
fn answer(w: &mut World, tid: u32, m: Msg, through: u64) {
    let (id, sent_to) = (m.words[0], m.words[1]);
    if sent_to != through {
        w.faults.push(format!(
            "server {tid} took {id:#x} through {through:#x}, sent to {sent_to:#x} (index {} reused)",
            ix(through)
        ));
    }
    if let Ok(to) = reply(&mut w.h, S, KS, tid, msg(id, sent_to)) {
        w.wake(to);
        w.replied.insert(id);
    }
}

/// One turn of a server; `waiting` is the endpoint it is blocked receiving
/// through.
fn server(w: &mut World, tid: u32, waiting: &mut Option<u64>, last: bool) {
    if let Some(through) = *waiting {
        match look(w, S, KS, tid, last) {
            None => return,
            Some(Polled::Done(Some(g))) if !last => answer(w, tid, g.d.msg, through),
            Some(_) => {}
        }
        *waiting = None;
    }
    if last {
        return;
    }
    let Some(through) = w.endpoint(S) else { return };
    if let Ok(went) = receive(&mut w.h, S, KS, tid, EP, 0) {
        w.wake(went.wake);
        match went.now {
            Now::Done(Some(g)) => answer(w, tid, g.d.msg, through),
            Now::Done(None) => w.faults.push(format!("server {tid} took no request")),
            Now::Wait => *waiting = Some(through),
        }
    }
}

/// Whether a call is queued through C's copy, not yet taken: what a revoke
/// races.
fn in_flight(h: &Held) -> bool {
    CALLERS.into_iter().any(|t| matches!(h.ipc.th[t as usize], TState::SendBlocked { .. }))
}

/// Revoke the endpoint and delete it, waking whom each step releases, then
/// make a new one.
fn revoke(w: &mut World, r: usize) {
    for call in [Call::Revoke { slot: EP }, Call::Delete { slot: EP }] {
        run(&mut w.h, S, KS, call).unwrap();
        let woken = released(&mut w.h);
        w.wake(woken);
    }
    assert!(w.endpoint(C).is_none(), "revoke {r}: C kept its copy");
    let bad = super::invariants::broken(&w.h);
    assert!(bad.is_empty(), "revoke {r}: {bad:?}");
    hand_out(w);
}

#[test]
fn a_revoke_under_calls_in_flight_ends_each_once_and_reaches_no_freed_endpoint() {
    let world = Arc::new(Mutex::new(world()));
    let stop = Arc::new(AtomicBool::new(false));
    let mut threads = Vec::new();
    for tid in CALLERS {
        let (w, st) = (Arc::clone(&world), Arc::clone(&stop));
        threads.push(thread::spawn(move || {
            let (mut n, mut pending) = (0, None);
            while !st.load(Ordering::Relaxed) {
                let mut g = w.lock().unwrap();
                caller(&mut g, tid, &mut n, &mut pending, false);
                settled(&mut g, "a caller");
            }
            caller(&mut w.lock().unwrap(), tid, &mut n, &mut pending, true);
        }));
    }
    for tid in SERVERS {
        let (w, st) = (Arc::clone(&world), Arc::clone(&stop));
        threads.push(thread::spawn(move || {
            let mut waiting = None;
            while !st.load(Ordering::Relaxed) {
                {
                    let mut g = w.lock().unwrap();
                    server(&mut g, tid, &mut waiting, false);
                    settled(&mut g, "a server");
                }
                // Slower than the callers, so calls queue for a revoke to cut.
                thread::sleep(Duration::from_micros(20));
            }
            server(&mut w.lock().unwrap(), tid, &mut waiting, true);
        }));
    }
    assert_eq!(threads.len() + 1, 8, "with the revoker");
    let mut busy = 0;
    for r in 0..REVOKES {
        thread::sleep(Duration::from_micros(300));
        let until = Instant::now() + Duration::from_millis(500);
        while !in_flight(&world.lock().unwrap().h) && Instant::now() < until {
            thread::yield_now();
        }
        let mut g = world.lock().unwrap();
        busy += usize::from(in_flight(&g.h));
        revoke(&mut g, r);
        settled(&mut g, "a revoke");
    }
    stop.store(true, Ordering::Relaxed);
    for t in threads {
        t.join().unwrap();
    }
    let w = world.lock().unwrap();
    assert!(w.faults.is_empty(), "{:?}", w.faults);
    let both: Vec<_> = w.answered.intersection(&w.cancelled).collect();
    assert!(both.is_empty(), "calls both answered and cancelled: {both:x?}");
    let lost: Vec<_> = w.replied.difference(&w.answered).collect();
    assert!(lost.is_empty(), "answers that never reached their caller: {lost:x?}");
    let unasked: Vec<_> = w.answered.difference(&w.replied).collect();
    assert!(unasked.is_empty(), "calls answered that S never replied to: {unasked:x?}");
    let bad = super::invariants::broken(&w.h);
    assert!(bad.is_empty(), "{bad:?}");
    let reused = w.made.len() - w.made.iter().map(|&o| ix(o)).collect::<HashSet<_>>().len();
    assert!(reused >= REVOKES / 2, "only {reused} endpoints reused a freed index");
    assert!(busy >= REVOKES * 5 / 6, "only {busy} of {REVOKES} revokes found a call queued");
    assert!(w.answered.len() >= REVOKES / 10, "only {} calls answered", w.answered.len());
    assert!(w.cancelled.len() >= REVOKES / 4, "only {} calls cancelled", w.cancelled.len());
}
