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

//! Duplication and transfer into a full handle table, on eight threads
//! (core::step and core::rendezvous under the one lock the kernel holds):
//! F has a table of eight slots, all held. Three threads of F copy and
//! mint into it, two receive capabilities into it, and one frees a slot
//! now and then and fills it again; two threads of C send F copies of C's
//! notification. A copy or mint into a held slot is refused as Occupied
//! (EBUSY), a capability with nowhere to land as NoLanding (EINVAL) and one
//! with no receiver as NoReceiver (EAGAIN), and nothing else; no refusal
//! changes a table; no object is made or lost; each sender keeps its
//! capability as it was; and the state is whole after every step.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::core_rule::ipc::{IpcError, Msg, RIGHT_GRANT, RIGHT_RECV, RIGHT_SEND};
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::rendezvous::{give_up, poll, receive, send, Now, Polled};
use super::core_rule::waits::Refused;
use super::core_rule::{Call, Cap, CapError, SlotRef, KIND_ENDPOINT, KIND_NOTIFICATION};

const C: u32 = 1;
const KC: usize = 0xC5;
const F: u32 = 2;
const KF: usize = 0xF5;
/// F: its endpoint at 1, its notification at 2, copies of it at 3 to 7, the
/// slots the threads of F work in (eight
/// slots, 0 never held). C: the endpoint of F at 1, its notification at 2,
/// the copy sender u carries at 3 + u.
const SLOTS: usize = 8;
const EP: u32 = 1;
const NOTE: u32 = 2;
/// The slot the churner frees and fills; the copiers work in 3 to 6, and a
/// receiver lands in this one or in one of theirs.
const FREED: u32 = 7;
const COPIERS: [u32; 3] = [200, 201, 202];
const RECEIVERS: [u32; 2] = [203, 204];
const CHURNER: u32 = 205;
const SENDERS: [u32; 2] = [100, 101];
const STEPS: usize = 20_000;

/// One turn of a thread: the world, its count of turns, and whether it is
/// its last. It answers how long the thread stays off the lock after it.
type Turn = Box<dyn FnMut(&mut World, u64, bool) -> Duration + Send>;
/// The rest of a thread with nothing to do: a receiver that is blocked is not
/// run by the kernel either, and one that only polls would keep the lock from
/// the threads that fill the table.
const REST: Duration = Duration::from_micros(100);

fn held(h: &Held, pid: u32) -> usize {
    h.tables[pid as usize].slots.iter().filter(|s| s.is_some()).count()
}

fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, C, KC, 1 << CLASS_IPC, 16);
    open(&mut h, F, KF, 1 << CLASS_IPC, SLOTS);
    for t in SENDERS {
        join(&mut h, C, KC, t);
    }
    for t in COPIERS.into_iter().chain(RECEIVERS).chain([CHURNER]) {
        join(&mut h, F, KF, t);
    }
    make(&mut h, F, KF, KIND_ENDPOINT, EP).unwrap();
    make(&mut h, F, KF, KIND_NOTIFICATION, NOTE).unwrap();
    let all = h.tables[F as usize].slots[NOTE as usize].unwrap().rights;
    for s in 3..SLOTS as u32 {
        run(&mut h, F, KF, Call::Copy { src: NOTE, dst: s, rights: all }).unwrap();
    }
    let mut ep = h.tables[F as usize].slots[EP as usize].unwrap();
    ep.rights = RIGHT_SEND | RIGHT_GRANT;
    ep.parent = Some(SlotRef { pid: F, handle: EP });
    h.tables[C as usize].slots[EP as usize] = Some(ep);
    super::core_rule::links::rebuild(&mut h.tables);
    make(&mut h, C, KC, KIND_NOTIFICATION, NOTE).unwrap();
    let all = h.tables[C as usize].slots[NOTE as usize].unwrap().rights;
    for u in 0..SENDERS.len() as u32 {
        run(&mut h, C, KC, Call::Copy { src: NOTE, dst: 3 + u, rights: all }).unwrap();
    }
    assert_eq!(held(&h, F), SLOTS - 1, "F starts full");
    h
}

struct World {
    h: Held,
    /// Objects in use, fixed once the world is made: nothing makes one.
    objects: usize,
    /// What each sender carries, as it must stay.
    carried: Vec<Cap>,
    faults: Vec<String>,
    /// Refusals seen for a full table, and capabilities landed in it.
    refused: usize,
    landed: usize,
}

impl World {
    fn plain(&mut self, who: &str, got: Refused, plain: &[Refused]) {
        if plain.contains(&got) {
            self.refused += 1;
        } else {
            self.faults.push(format!("{who} refused with {got:?}, not {plain:?}"));
        }
    }

    /// After every step: no object made or lost, no table past its slots,
    /// each sender's capability as it was, and the state whole.
    fn check(&mut self, step: &str) {
        let used = self.h.objects.used.iter().filter(|&&u| u).count();
        if used != self.objects {
            self.faults.push(format!("{step}: {used} objects in use, not {}", self.objects));
        }
        if self.h.tables[F as usize].slots.len() != SLOTS {
            self.faults.push(format!("{step}: F's table grew past its {SLOTS} slots"));
        }
        for (u, k) in self.carried.iter().enumerate() {
            let now = self.h.tables[C as usize].slots[3 + u];
            if now.map(|n| (n.object, n.rights, n.badge)) != Some((k.object, k.rights, k.badge)) {
                self.faults.push(format!("{step}: sender {u} carries {now:?}, not {k:?}"));
            }
        }
        let bad = super::invariants::broken(&self.h);
        if !bad.is_empty() {
            self.faults.push(format!("{step}: {bad:?}"));
        }
    }
}

/// A copy or a mint into slot `dst` of F: done into an empty slot,
/// refused as Occupied into a held one.
fn copier(w: &mut World, tid: u32, n: u64) {
    let dst = 3 + (n % 4) as u32;
    let full = w.h.tables[F as usize].slots[dst as usize].is_some();
    let call = if n % 2 == 0 {
        Call::Copy { src: NOTE, dst, rights: RIGHT_SEND }
    } else {
        Call::Mint { src: EP, dst, rights: RIGHT_RECV, badge: n }
    };
    let before = w.h.tables[F as usize].slots.clone();
    match run(&mut w.h, F, KF, call) {
        Ok(()) if full => w.faults.push(format!("{tid}: {call:?} into a held slot ran")),
        Ok(()) => {}
        Err(e) => {
            if w.h.tables[F as usize].slots != before {
                w.faults.push(format!("{tid}: a refused {call:?} changed F's table"));
            }
            let plain = [Refused::Cap(CapError::Occupied)];
            w.plain("a copy", e, &plain);
            if !full {
                w.faults.push(format!("{tid}: {call:?} into an empty slot refused: {e:?}"));
            }
        }
    }
}

/// One turn of a receiver, landing what comes in slot `land` of F;
/// `waiting` is whether it is blocked receiving.
fn receiver(w: &mut World, tid: u32, waiting: &mut bool, n: u64, last: bool) {
    if *waiting {
        let p = if last { give_up(&mut w.h, F, KF, tid) } else { poll(&mut w.h, F, KF, tid) };
        match p {
            Polled::Pending => return,
            Polled::Done(Some(g)) if g.landed != 0 => {
                w.landed += 1;
                if g.landed as usize >= SLOTS {
                    w.faults.push(format!("{tid}: landed past the table at {}", g.landed));
                }
            }
            _ => {}
        }
        *waiting = false;
    }
    if last {
        return;
    }
    let land = if n % 2 == 0 { FREED } else { 3 + (n % 4) as u32 };
    match receive(&mut w.h, F, KF, tid, EP, land) {
        Ok(went) => *waiting = went.now == Now::Wait,
        Err(e) => w.faults.push(format!("{tid}: receive refused {e:?}")),
    }
}

/// Free slot 7 of F now and then, and fill it again the next time.
fn churner(w: &mut World) {
    let slot = FREED;
    let call = if w.h.tables[F as usize].slots[slot as usize].is_some() {
        Call::Delete { slot }
    } else {
        Call::Copy { src: EP, dst: slot, rights: RIGHT_RECV }
    };
    if let Err(e) = run(&mut w.h, F, KF, call) {
        w.faults.push(format!("the churner's {call:?} refused: {e:?}"));
    }
}

/// A sender carries its copy of C's notification to F: it lands, or it is
/// refused for want of a receiver or of a free slot.
fn sender(w: &mut World, u: usize) {
    let tid = SENDERS[u];
    let before = w.h.tables[F as usize].slots.clone();
    match send(&mut w.h, C, KC, tid, EP, Msg::EMPTY, false, 3 + u as u32) {
        Ok(went) => {
            if went.now != Now::Done(None) {
                w.faults.push(format!("sender {u}: a send with a capability blocked"));
            }
            let after = &w.h.tables[F as usize].slots;
            let changed: Vec<usize> = (0..SLOTS).filter(|&s| before[s] != after[s]).collect();
            if changed.len() != 1 || before[changed[0]].is_some() {
                w.faults.push(format!("sender {u}: landed in {changed:?}, not one empty slot"));
            }
        }
        Err(e) => {
            if w.h.tables[F as usize].slots != before {
                w.faults.push(format!("sender {u}: a refused send changed F's table"));
            }
            let plain = [Refused::Ipc(IpcError::NoReceiver), Refused::Ipc(IpcError::NoLanding)];
            w.plain("a send", e, &plain);
        }
    }
}

#[test]
fn a_full_table_refuses_copies_and_transfers_plainly_and_loses_nothing() {
    let h = world();
    let objects = h.objects.used.iter().filter(|&&u| u).count();
    let carried = (0..SENDERS.len()).map(|u| h.tables[C as usize].slots[3 + u].unwrap()).collect();
    let mut w = World { h, objects, carried, faults: Vec::new(), refused: 0, landed: 0 };
    w.check("the start");
    let world = Arc::new(Mutex::new(w));
    let stop = Arc::new(AtomicBool::new(false));
    let steps = Arc::new(AtomicUsize::new(0));
    let mut threads = Vec::new();
    let spawn = |threads: &mut Vec<_>, name: &'static str, mut turn: Turn| {
        let (w, st, n) = (Arc::clone(&world), Arc::clone(&stop), Arc::clone(&steps));
        threads.push(thread::spawn(move || {
            let mut i = 0;
            while !st.load(Ordering::Relaxed) {
                let mut g = w.lock().unwrap();
                let rest = turn(&mut g, i, false);
                g.check(name);
                drop(g);
                if rest.is_zero() {
                    thread::yield_now();
                } else {
                    thread::sleep(rest);
                }
                i += 1;
                n.fetch_add(1, Ordering::Relaxed);
            }
            let mut g = w.lock().unwrap();
            turn(&mut g, i, true);
            g.check(name);
        }));
    };
    for tid in COPIERS {
        spawn(
            &mut threads,
            "a copier",
            Box::new(move |w, n, last| {
                if !last {
                    copier(w, tid, n)
                }
                Duration::ZERO
            }),
        );
    }
    for tid in RECEIVERS {
        let mut waiting = false;
        spawn(
            &mut threads,
            "a receiver",
            Box::new(move |w, n, last| {
                receiver(w, tid, &mut waiting, n, last);
                if waiting {
                    REST
                } else {
                    Duration::ZERO
                }
            }),
        );
    }
    spawn(
        &mut threads,
        "the churner",
        Box::new(|w, _, last| {
            if !last {
                churner(w);
            }
            // Seldom, so F is full at most moments.
            REST
        }),
    );
    for u in 0..SENDERS.len() {
        spawn(
            &mut threads,
            "a sender",
            Box::new(move |w, _, last| {
                if !last {
                    sender(w, u)
                }
                Duration::ZERO
            }),
        );
    }
    assert_eq!(threads.len(), 8);
    // At least STEPS steps, and on, within two minutes, until both
    // floors below are met: a landing needs the churner, a receiver and a
    // sender to meet, which the scheduler may put off past any count.
    let until = Instant::now() + Duration::from_secs(120);
    loop {
        thread::sleep(Duration::from_millis(5));
        let enough = {
            let w = world.lock().unwrap();
            w.refused >= STEPS / 10 && w.landed > 0
        };
        if steps.load(Ordering::Relaxed) >= STEPS && (enough || Instant::now() > until) {
            break;
        }
    }
    stop.store(true, Ordering::Relaxed);
    for t in threads {
        t.join().unwrap();
    }
    let w = world.lock().unwrap();
    assert!(w.faults.is_empty(), "{:?}", &w.faults[..w.faults.len().min(5)]);
    assert!(w.refused >= STEPS / 10, "only {} refusals for a full table", w.refused);
    assert!(w.landed > 0, "no capability landed in a slot the churner freed");
}
