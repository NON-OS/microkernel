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

//! One wait served by several sources, the sources and the object closed
//! under it, on eight threads (core::notice and core::step under the one
//! lock the kernel holds; capabilities::calls::wait has a thread wait on one
//! notification, which any number of sources signal through copies of
//! their own): three threads of W wait on W's notification, three threads
//! of P each signal it through a copy of their own, the leader of P closes
//! one source at a time (deletes its copy, gives it back after), and the
//! leader of W closes the notification itself and hands out a new one.
//! Closing a source wakes and unlists no waiter and keeps the bits it and
//! the others signalled; a source signals only while it holds its copy; a
//! waiter only takes bits signalled on the notification it waits on;
//! closing the notification wakes every waiter; no wake is lost; and the
//! state is whole after every step.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::core_rule::ipc::{ix, IpcError, RIGHT_SIGNAL};
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::notice::{released, signal, wait};
use super::core_rule::waits::Refused;
use super::core_rule::{Call, SlotRef, KIND_NOTIFICATION};

const W: u32 = 1;
const KW: usize = 0x1A;
const P: u32 = 2;
const KP: usize = 0x2A;
/// W: its notification at 1. P: a copy of it at 1, and source u's own copy
/// of that at 2 + u.
const NOTE: u32 = 1;
const WAITERS: [u32; 3] = [100, 101, 102];
const SOURCES: [u32; 3] = [200, 201, 202];
const CLOSES: usize = 300;
const TIDS: usize = 300;

struct World {
    h: Held,
    /// The bits signalled on each notification, by the object it is.
    signalled: HashMap<u64, u64>,
    woken: Vec<bool>,
    /// What each waiter believes: listed on the notification, asleep.
    listed: Vec<bool>,
    faults: Vec<String>,
    taken: usize,
    cut: usize,
}

impl World {
    fn wake(&mut self, ts: impl IntoIterator<Item = u32>) {
        for t in ts {
            self.woken[t as usize] = true;
        }
    }

    fn note(&self) -> Option<u64> {
        self.h.tables[W as usize].slots[NOTE as usize].map(|k| k.object)
    }

    fn word(&self) -> Option<u64> {
        self.note().map(|o| self.h.notes.word[ix(o)])
    }

    /// After every step: a waiter asleep listed is still listed unless the
    /// step that unlisted it woke it, and the state is whole.
    fn check(&mut self, step: &str) {
        for t in WAITERS {
            let still = self.h.waits.via.get(t as usize).is_some_and(|v| v.is_some());
            if self.listed[t as usize] && !still && !self.woken[t as usize] {
                self.faults.push(format!("{step} unlisted waiter {t} and did not wake it"));
            }
        }
        let bad = super::invariants::broken(&self.h);
        if !bad.is_empty() {
            self.faults.push(format!("{step}: {bad:?}"));
        }
    }
}

/// Copies of W's notification for P and each of its sources.
fn hand_out(h: &mut Held) {
    let mut k = h.tables[W as usize].slots[NOTE as usize].unwrap();
    k.rights = RIGHT_SIGNAL;
    k.parent = Some(SlotRef { pid: W, handle: NOTE });
    h.tables[P as usize].slots[1] = Some(k);
    super::core_rule::links::rebuild(&mut h.tables);
    for u in 0..SOURCES.len() as u32 {
        if h.tables[P as usize].slots[2 + u as usize].is_none() {
            run(h, P, KP, Call::Copy { src: 1, dst: 2 + u, rights: RIGHT_SIGNAL }).unwrap();
        }
    }
}

fn world() -> World {
    let mut h = Held::new(0, 0);
    open(&mut h, W, KW, 1 << CLASS_IPC, 8);
    open(&mut h, P, KP, 1 << CLASS_IPC, 8);
    for t in WAITERS {
        join(&mut h, W, KW, t);
    }
    for t in SOURCES {
        join(&mut h, P, KP, t);
    }
    make(&mut h, W, KW, KIND_NOTIFICATION, NOTE).unwrap();
    hand_out(&mut h);
    World {
        h,
        signalled: HashMap::new(),
        woken: vec![false; TIDS],
        listed: vec![false; TIDS],
        faults: Vec::new(),
        taken: 0,
        cut: 0,
    }
}

/// One turn of a waiter, as capabilities::calls::wait runs it.
fn waiter(w: &mut World, tid: u32, last: bool) {
    let t = tid as usize;
    if w.listed[t] {
        let woken = std::mem::take(&mut w.woken[t]);
        if !woken && !last {
            return;
        }
        w.listed[t] = false;
    }
    if last {
        w.h.waits.unlist(tid);
        return;
    }
    let object = w.note();
    match wait(&mut w.h, W, KW, tid, NOTE, true) {
        Err(_) => w.h.waits.unlist(tid),
        Ok(0) => w.listed[t] = true,
        Ok(bits) => {
            w.h.waits.unlist(tid);
            w.taken += 1;
            let sent = object.and_then(|o| w.signalled.get(&o)).copied().unwrap_or(0);
            if bits & !sent != 0 {
                w.faults.push(format!("waiter {tid} took {bits:#b}, signalled {sent:#b}"));
            }
        }
    }
}

/// Source u signals its bit through its own copy: done while it holds the
/// copy, refused as Empty once it is closed.
fn source(w: &mut World, u: usize) {
    let (tid, slot) = (SOURCES[u], 2 + u as u32);
    let bit = 1u64 << u;
    let holds = w.h.tables[P as usize].slots[slot as usize];
    match signal(&mut w.h, P, KP, tid, slot, bit) {
        Ok(woken) => {
            match holds {
                Some(k) => *w.signalled.entry(k.object).or_insert(0) |= bit,
                None => w.faults.push(format!("source {u} signalled with its copy closed")),
            }
            w.wake(woken);
        }
        Err(Refused::Ipc(IpcError::Empty)) if holds.is_none() => {}
        Err(e) => w.faults.push(format!("source {u} refused {e:?} holding {holds:?}")),
    }
}

/// Close source `u`: delete its copy. No waiter is woken or unlisted, and
/// the bits pending stay.
fn close_source(w: &mut World, u: usize) {
    let slot = 2 + u as u32;
    if w.h.tables[P as usize].slots[slot as usize].is_none() {
        let _ = run(&mut w.h, P, KP, Call::Copy { src: 1, dst: slot, rights: RIGHT_SIGNAL });
        return;
    }
    let (word, via) = (w.word(), WAITERS.map(|t| w.h.waits.via.get(t as usize).copied().flatten()));
    run(&mut w.h, P, KP, Call::Delete { slot }).unwrap();
    let woken = released(&mut w.h);
    if woken.iter().any(|t| WAITERS.contains(t)) {
        w.faults.push(format!("closing source {u} woke waiters {woken:?}"));
    }
    if WAITERS.map(|t| w.h.waits.via.get(t as usize).copied().flatten()) != via {
        w.faults.push(format!("closing source {u} moved a waiter"));
    }
    if w.word() != word {
        w.faults.push(format!("closing source {u} changed the bits pending"));
    }
    w.wake(woken);
    w.cut += 1;
}

/// Close the notification itself, waking whom it releases, and hand out
/// a new one.
fn close_note(w: &mut World, r: usize) {
    for call in [Call::Revoke { slot: NOTE }, Call::Delete { slot: NOTE }] {
        run(&mut w.h, W, KW, call).unwrap();
        let woken = released(&mut w.h);
        w.wake(woken);
    }
    for t in WAITERS {
        if w.h.waits.via.get(t as usize).is_some_and(|v| v.is_some()) {
            w.faults.push(format!("close {r}: waiter {t} still listed on a closed notification"));
        }
    }
    make(&mut w.h, W, KW, KIND_NOTIFICATION, NOTE).unwrap();
    hand_out(&mut w.h);
}

#[test]
fn closing_sources_under_a_wait_keeps_it_and_closing_its_object_ends_it() {
    let world = Arc::new(Mutex::new(world()));
    let stop = Arc::new(AtomicBool::new(false));
    let mut threads = Vec::new();
    for tid in WAITERS {
        let (w, st) = (Arc::clone(&world), Arc::clone(&stop));
        threads.push(thread::spawn(move || {
            while !st.load(Ordering::Relaxed) {
                let mut g = w.lock().unwrap();
                waiter(&mut g, tid, false);
                g.check("a waiter");
            }
            waiter(&mut w.lock().unwrap(), tid, true);
        }));
    }
    for u in 0..SOURCES.len() {
        let (w, st) = (Arc::clone(&world), Arc::clone(&stop));
        threads.push(thread::spawn(move || {
            while !st.load(Ordering::Relaxed) {
                {
                    let mut g = w.lock().unwrap();
                    source(&mut g, u);
                    g.check("a source");
                }
                thread::sleep(Duration::from_micros(30));
            }
        }));
    }
    {
        let (w, st) = (Arc::clone(&world), Arc::clone(&stop));
        threads.push(thread::spawn(move || {
            let mut n = 0;
            while !st.load(Ordering::Relaxed) {
                {
                    let mut g = w.lock().unwrap();
                    close_source(&mut g, n % SOURCES.len());
                    g.check("closing a source");
                }
                n += 1;
                thread::sleep(Duration::from_micros(50));
            }
        }));
    }
    assert_eq!(threads.len() + 1, 8, "with W's leader");
    let listed = Arc::new(AtomicUsize::new(0));
    // At least CLOSES closes, and on until the others have had turns
    // enough, however few cores they share: the floors below.
    let until = Instant::now() + Duration::from_secs(20);
    let mut r = 0;
    loop {
        thread::sleep(Duration::from_micros(300));
        let mut g = world.lock().unwrap();
        let enough = listed.load(Ordering::Relaxed) >= CLOSES
            && g.cut >= CLOSES / 2
            && g.taken >= CLOSES / 3;
        if r >= CLOSES && (enough || Instant::now() > until) {
            break;
        }
        let n = WAITERS.iter().filter(|&&t| g.listed[t as usize]).count();
        listed.fetch_add(n, Ordering::Relaxed);
        close_note(&mut g, r);
        g.check("closing the notification");
        r += 1;
    }
    stop.store(true, Ordering::Relaxed);
    for t in threads {
        t.join().unwrap();
    }
    let w = world.lock().unwrap();
    assert!(w.faults.is_empty(), "{:?}", &w.faults[..w.faults.len().min(5)]);
    assert!(super::invariants::broken(&w.h).is_empty());
    let listed = listed.load(Ordering::Relaxed);
    assert!(listed >= CLOSES, "closes found only {listed} waiters listed");
    assert!(w.cut >= CLOSES / 2, "only {} sources closed", w.cut);
    assert!(w.taken >= CLOSES / 3, "waiters took bits only {} times", w.taken);
}
