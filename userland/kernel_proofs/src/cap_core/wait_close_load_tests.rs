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

//! Calls and notification waits closed while they wait, on eight threads
//! (core::rendezvous and core::notice under the one lock the kernel holds,
//! each blocked thread asleep until a step names it to wake, as
//! capabilities::calls sleeps it): two threads of C call S with numbered
//! requests, two threads of S answer each with its own number, two threads
//! of C signal C's notification and two wait on it, and the leader of C
//! closes the endpoint and the notification again and again and makes new
//! ones. Each call ends once, with the reply to it or cancelled (a call S
//! has taken outlives the close and is answered; one still queued is
//! cancelled), and every reply S gave reaches its caller; a waiter only
//! takes bits signalled on the notification it waits on, never on one
//! closed before it; every thread whose call or wait ended was woken by
//! the step that ended it; and the state is whole at every close and at
//! the end.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::core_rule::ipc::{Msg, TState, MSG_WORDS, RIGHT_RECV};
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::notice::{released, signal, wait};
use super::core_rule::rendezvous::{give_up, poll, receive, reply, send, Now, Polled};
use super::core_rule::{Call, SlotRef, KIND_ENDPOINT, KIND_NOTIFICATION};

const C: u32 = 1;
const KC: usize = 0xC3;
const S: u32 = 2;
const KS: usize = 0x53;
const CLOSES: usize = 300;
/// C: the endpoint at 1, the notification at 2. S: a copy of the
/// endpoint to receive through at 1.
const EP: u32 = 1;
const NOTE: u32 = 2;
const CALLERS: [u32; 2] = [100, 101];
const SIGNALLERS: [u32; 2] = [102, 103];
const WAITERS: [u32; 2] = [104, 105];
const SERVERS: [u32; 2] = [200, 201];
const TIDS: usize = 300;

struct World {
    h: Held,
    /// Calls that ended with their reply, and that ended without one.
    answered: HashSet<u64>,
    cancelled: HashSet<u64>,
    /// Calls S answered and the core took the answer.
    replied: HashSet<u64>,
    /// The bits signalled on each notification, by the object it is.
    signalled: HashMap<u64, u64>,
    woken: Vec<bool>,
    faults: Vec<String>,
}

impl World {
    fn wake(&mut self, ts: impl IntoIterator<Item = u32>) {
        for t in ts {
            self.woken[t as usize] = true;
        }
    }

    fn note_object(&self) -> Option<u64> {
        self.h.tables[C as usize].slots[NOTE as usize].map(|k| k.object)
    }
}

fn msg(id: u64) -> Msg {
    let mut words = [0; MSG_WORDS];
    words[0] = id;
    Msg { words, len: 8 }
}

/// A new endpoint and notification in C, and a copy of the endpoint for S
/// to receive through.
fn make_both(h: &mut Held) {
    make(h, C, KC, KIND_ENDPOINT, EP).unwrap();
    make(h, C, KC, KIND_NOTIFICATION, NOTE).unwrap();
    let mut ep = h.tables[C as usize].slots[EP as usize].unwrap();
    ep.rights = RIGHT_RECV;
    ep.parent = Some(SlotRef { pid: C, handle: EP });
    h.tables[S as usize].slots[EP as usize] = Some(ep);
    super::core_rule::links::rebuild(&mut h.tables);
}

fn world() -> World {
    let mut h = Held::new(0, 0);
    open(&mut h, C, KC, 1 << CLASS_IPC, 16);
    open(&mut h, S, KS, 1 << CLASS_IPC, 16);
    for t in CALLERS.into_iter().chain(SIGNALLERS).chain(WAITERS) {
        join(&mut h, C, KC, t);
    }
    for t in SERVERS {
        join(&mut h, S, KS, t);
    }
    make_both(&mut h);
    World {
        h,
        answered: HashSet::new(),
        cancelled: HashSet::new(),
        replied: HashSet::new(),
        signalled: HashMap::new(),
        woken: vec![false; TIDS],
        faults: Vec::new(),
    }
}

/// After every step: a thread whose call has ended (it runs again, its
/// call still recorded) was named to wake by the step that ended it. A
/// close wakes every such thread, as the kernel's recheck does, so this is
/// looked at at once, before a close could hide a wake a step forgot.
fn settled(w: &mut World, step: &str) {
    for t in CALLERS.into_iter().chain(SERVERS) {
        let ended = w.h.waits.thread(t).is_some() && w.h.ipc.th[t as usize] == TState::Running;
        if ended && !w.woken[t as usize] {
            w.faults.push(format!("thread {t}: {step} ended its call and did not wake it"));
        }
    }
}

/// A blocked thread looks at its call once woken, or at the end (`last`),
/// when it gives up; a call found ended without a wake is a lost wake.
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

/// One turn of a caller; `pending` is the request it waits on an answer to.
fn caller(w: &mut World, tid: u32, n: &mut u64, pending: &mut Option<u64>, last: bool) {
    if let Some(id) = *pending {
        match look(w, C, KC, tid, last) {
            None => return,
            Some(Polled::Done(Some(g))) if g.d.msg.words[0] == id => drop(w.answered.insert(id)),
            Some(Polled::Done(got)) => w.faults.push(format!("call {id:#x} answered with {got:?}")),
            Some(Polled::Cancelled) | Some(Polled::Pending) => drop(w.cancelled.insert(id)),
        }
        *pending = None;
    }
    if last {
        return;
    }
    let id = (u64::from(tid) << 32) | *n;
    *n += 1;
    match send(&mut w.h, C, KC, tid, EP, msg(id), true, 0) {
        Ok(went) => {
            w.wake(went.wake);
            match went.now {
                Now::Wait => *pending = Some(id),
                Now::Done(d) => w.faults.push(format!("call {id:#x} done at once: {d:?}")),
            }
        }
        Err(_) => drop(w.cancelled.insert(id)),
    }
}

/// Answer the request taken, with its own number.
fn answer(w: &mut World, tid: u32, id: u64) {
    if let Ok(to) = reply(&mut w.h, S, KS, tid, msg(id)) {
        w.wake(to);
        w.replied.insert(id);
    }
}

/// One turn of a server; `waiting` is whether it is blocked receiving.
fn server(w: &mut World, tid: u32, waiting: &mut bool, last: bool) {
    if *waiting {
        match look(w, S, KS, tid, last) {
            None => return,
            Some(Polled::Done(Some(g))) if !last => answer(w, tid, g.d.msg.words[0]),
            Some(_) => {}
        }
        *waiting = false;
    }
    if last {
        return;
    }
    if let Ok(went) = receive(&mut w.h, S, KS, tid, EP, 0) {
        w.wake(went.wake);
        match went.now {
            Now::Done(Some(g)) => answer(w, tid, g.d.msg.words[0]),
            Now::Done(None) => w.faults.push(format!("server {tid} took no request")),
            Now::Wait => *waiting = true,
        }
    }
}

fn signaller(w: &mut World, tid: u32) {
    let bit = 1u64 << (tid - SIGNALLERS[0]);
    let Some(object) = w.note_object() else { return };
    if let Ok(woken) = signal(&mut w.h, C, KC, tid, NOTE, bit) {
        *w.signalled.entry(object).or_insert(0) |= bit;
        w.wake(woken);
    }
}

/// One turn of a waiter, as capabilities::calls::wait runs it; `listed` is
/// whether it sleeps listed on the notification.
fn waiter(w: &mut World, tid: u32, listed: &mut bool, taken: &mut u64, last: bool) {
    if *listed {
        let woken = std::mem::take(&mut w.woken[tid as usize]);
        let still = w.h.waits.via.get(tid as usize).is_some_and(|v| v.is_some());
        if !woken && !still {
            w.faults.push(format!("waiter {tid}: unlisted and no one woke it"));
        }
        if !woken && !last {
            return;
        }
        *listed = false;
    }
    if last {
        w.h.waits.unlist(tid);
        return;
    }
    let object = w.note_object();
    match wait(&mut w.h, C, KC, tid, NOTE, true) {
        Err(_) => w.h.waits.unlist(tid),
        Ok(0) => *listed = true,
        Ok(bits) => {
            w.h.waits.unlist(tid);
            *taken += 1;
            let sent = object.and_then(|o| w.signalled.get(&o)).copied().unwrap_or(0);
            if bits & !sent != 0 {
                w.faults.push(format!("waiter {tid} took {bits:#b}, signalled {sent:#b}"));
            }
        }
    }
}

/// Whether a caller is blocked in its call or a waiter listed: what a
/// close races.
fn blocked(h: &Held) -> bool {
    let calling = CALLERS
        .into_iter()
        .any(|t| h.waits.thread(t).is_some() && h.ipc.th[t as usize] != TState::Running);
    let listed =
        WAITERS.into_iter().any(|t| h.waits.via.get(t as usize).is_some_and(|v| v.is_some()));
    calling || listed
}

/// Close the endpoint and the notification and make new ones, waking whom
/// each step releases.
fn close(w: &mut World, r: usize) {
    for slot in [EP, NOTE] {
        for call in [Call::Revoke { slot }, Call::Delete { slot }] {
            run(&mut w.h, C, KC, call).unwrap();
            let woken = released(&mut w.h);
            w.wake(woken);
        }
    }
    assert!(w.h.tables[S as usize].slots[EP as usize].is_none(), "close {r}: S kept its copy");
    let bad = super::invariants::broken(&w.h);
    assert!(bad.is_empty(), "close {r}: {bad:?}");
    make_both(&mut w.h);
}

#[test]
fn calls_and_waits_closed_on_eight_threads_end_once_and_lose_no_wake() {
    let world = Arc::new(Mutex::new(world()));
    let stop = Arc::new(AtomicBool::new(false));
    let taken = Arc::new(AtomicUsize::new(0));
    let mut threads = Vec::new();
    for tid in CALLERS {
        let (w, st) = (Arc::clone(&world), Arc::clone(&stop));
        threads.push(thread::spawn(move || {
            let (mut n, mut pending) = (0, None);
            while !st.load(Ordering::Relaxed) {
                {
                    let mut g = w.lock().unwrap();
                    caller(&mut g, tid, &mut n, &mut pending, false);
                    settled(&mut g, "caller");
                }
            }
            caller(&mut w.lock().unwrap(), tid, &mut n, &mut pending, true);
        }));
    }
    for tid in SERVERS {
        let (w, st) = (Arc::clone(&world), Arc::clone(&stop));
        threads.push(thread::spawn(move || {
            let mut waiting = false;
            while !st.load(Ordering::Relaxed) {
                {
                    let mut g = w.lock().unwrap();
                    server(&mut g, tid, &mut waiting, false);
                    settled(&mut g, "server");
                }
            }
            server(&mut w.lock().unwrap(), tid, &mut waiting, true);
        }));
    }
    for tid in SIGNALLERS {
        let (w, st) = (Arc::clone(&world), Arc::clone(&stop));
        threads.push(thread::spawn(move || {
            while !st.load(Ordering::Relaxed) {
                {
                    let mut g = w.lock().unwrap();
                    signaller(&mut g, tid);
                    settled(&mut g, "signaller");
                }
                thread::sleep(Duration::from_micros(50));
            }
        }));
    }
    for tid in WAITERS {
        let (w, st, t) = (Arc::clone(&world), Arc::clone(&stop), Arc::clone(&taken));
        threads.push(thread::spawn(move || {
            let (mut listed, mut n) = (false, 0);
            while !st.load(Ordering::Relaxed) {
                {
                    let mut g = w.lock().unwrap();
                    waiter(&mut g, tid, &mut listed, &mut n, false);
                    settled(&mut g, "waiter");
                }
            }
            waiter(&mut w.lock().unwrap(), tid, &mut listed, &mut n, true);
            t.fetch_add(n as usize, Ordering::Relaxed);
        }));
    }
    assert_eq!(threads.len(), 8);
    let mut busy = 0;
    for r in 0..CLOSES {
        thread::sleep(Duration::from_micros(300));
        let until = Instant::now() + Duration::from_millis(50);
        while !blocked(&world.lock().unwrap().h) && Instant::now() < until {
            thread::yield_now();
        }
        let mut g = world.lock().unwrap();
        busy += usize::from(blocked(&g.h));
        close(&mut g, r);
        settled(&mut g, "a close");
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
    assert!(lost.is_empty(), "replies S gave that never reached their caller: {lost:x?}");
    let unasked: Vec<_> = w.answered.difference(&w.replied).collect();
    assert!(unasked.is_empty(), "calls answered that S never replied to: {unasked:x?}");
    let bad = super::invariants::broken(&w.h);
    assert!(bad.is_empty(), "{bad:?}");
    assert!(busy >= CLOSES * 5 / 6, "only {busy} of {CLOSES} closes found a call or a wait to cut");
    assert!(w.answered.len() >= CLOSES / 10, "only {} calls answered", w.answered.len());
    assert!(
        taken.load(Ordering::Relaxed) >= CLOSES / 10,
        "waiters took bits only {} times",
        taken.load(Ordering::Relaxed)
    );
}
