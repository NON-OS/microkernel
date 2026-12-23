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

//! Grant, revoke and close under load (core::rendezvous::send carrying a
//! capability, core::revoke and member::leave closing a table, under the one
//! lock the kernel holds): three threads of C hand copies of C's notification
//! to the servers S1 and S2, two threads of each server receive them (one of
//! S2 waits on a notification between receives), one thread ends S2 thread by
//! thread, as the kernel ends a process, and opens it again under a new key,
//! and another revokes C's root again and again, each time once copies have
//! landed. At each revoke no copy is left in any process; when S2 has ended
//! it holds nothing and no thread of it is left inside a call; the state is
//! whole at every revoke, at every end and once all have stopped.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::core_rule::ipc::Msg;
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::{join, leave};
use super::core_rule::notice::wait;
use super::core_rule::rendezvous::{give_up, poll, receive, send, Now, Polled};
use super::core_rule::{Call, KIND_ENDPOINT, KIND_NOTIFICATION};

const C: u32 = 1;
const KC: usize = 0xC0AD;
const S1: u32 = 2;
const S2: u32 = 3;
const SENDERS: u32 = 3;
const RECEIVERS: u32 = 2;
const REVOKES: usize = 300;
/// C: the endpoint of S1 at 1, of S2 at 2 (send and grant), its
/// notification at 3, the copy sender u carries at 4 + u. S1 and S2: their
/// endpoint at 1, receiver j lands at 20 + j.
const ROOT: u32 = 3;
/// A notification of each server, at 2, that receiver 1 of S2 waits on
/// between receives, so a thread of S2 is often listed on it when S2 ends.
const NOTE: u32 = 2;

fn server_key(s: u32, generation: usize) -> usize {
    0x5000 + 0x100 * s as usize + generation
}

/// Open server `s` under `key` with its endpoint at 1, and give C a send
/// and grant capability to it at slot `s - 1`, as a spawn hands a parent the
/// endpoint of its child.
fn serve(h: &mut Held, s: u32, key: usize) {
    open(h, s, key, 1 << CLASS_IPC, 64);
    make(h, s, key, KIND_ENDPOINT, 1).unwrap();
    make(h, s, key, KIND_NOTIFICATION, NOTE).unwrap();
    let at = s - 1;
    if h.tables[C as usize].slots[at as usize].is_some() {
        run(h, C, KC, Call::Delete { slot: at }).unwrap();
    }
    let mut ep = h.tables[s as usize].slots[1].unwrap();
    ep.rights = 1 | 4;
    ep.parent = None;
    h.tables[C as usize].slots[at as usize] = Some(ep);
    super::core_rule::links::rebuild(&mut h.tables);
}

fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, C, KC, 1 << CLASS_IPC, 64);
    for u in 0..SENDERS {
        join(&mut h, C, KC, 100 + u);
    }
    make(&mut h, C, KC, KIND_NOTIFICATION, ROOT).unwrap();
    serve(&mut h, S1, server_key(S1, 0));
    serve(&mut h, S2, server_key(S2, 0));
    h
}

fn receiver_tid(s: u32, j: u32) -> u32 {
    100 * s + j
}

/// The slots, by process, that hold a capability derived from C's root.
fn copies(h: &Held) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for s in 4..4 + SENDERS {
        if h.tables[C as usize].slots[s as usize].is_some() {
            out.push((C, s));
        }
    }
    for p in [S1, S2] {
        for s in 20..20 + RECEIVERS {
            if h.tables[p as usize].slots.get(s as usize).copied().flatten().is_some() {
                out.push((p, s));
            }
        }
    }
    out
}

fn landed(h: &Held) -> bool {
    copies(h).iter().any(|&(p, _)| p != C)
}

fn sender(h: &mut Held, u: u32, n: u64) {
    let slot = 4 + u;
    if h.tables[C as usize].slots[slot as usize].is_none() {
        let rights = h.tables[C as usize].slots[ROOT as usize].map_or(0, |k| k.rights);
        let _ = run(h, C, KC, Call::Copy { src: ROOT, dst: slot, rights });
    }
    let ep = if n % 2 == 0 { 1 } else { 2 };
    let _ = send(h, C, KC, 100 + u, ep, Msg::EMPTY, false, slot);
}

/// One turn of receiver j of server s; `waiting` is whether it is blocked
/// in a receive, `mine` the key of the process it joined. A receiver of S2
/// that has ended joins S2 again only once it is opened anew, as a new
/// thread.
fn receiver(h: &mut Held, s: u32, j: u32, mine: &mut usize, waiting: &mut bool, n: u64) {
    let (tid, land) = (receiver_tid(s, j), 20 + j);
    let key = h.owners[s as usize];
    if !h.members[s as usize].contains(&tid) {
        *waiting = false;
        if !h.tables[s as usize].live || key == *mine {
            return;
        }
        join(h, s, key, tid);
        *mine = key;
    }
    if *waiting {
        let p = if n % 7 == 0 { give_up(h, s, key, tid) } else { poll(h, s, key, tid) };
        *waiting = p == Polled::Pending;
        return;
    }
    if s == S2 && j == 1 && n % 2 == 0 {
        let _ = wait(h, s, key, tid, NOTE, true);
        return;
    }
    if n % 3 == 0 && h.tables[s as usize].slots[land as usize].is_some() {
        let _ = run(h, s, key, Call::Delete { slot: land });
    }
    if h.tables[s as usize].slots[land as usize].is_none() {
        *waiting = receive(h, s, key, tid, 1, land).is_ok_and(|w| w.now == Now::Wait);
    }
}

/// Whether ending S2 now would find a copy landed or a thread of it inside
/// a call or listed on its notification.
fn busy_now(h: &Held) -> bool {
    let waiting = (0..RECEIVERS).any(|j| {
        let tid = receiver_tid(S2, j);
        h.waits.thread(tid).is_some() || h.waits.via.get(tid as usize).is_some_and(|v| v.is_some())
    });
    waiting || landed(h)
}

/// One step of ending S2 as the kernel ends a process: one of its threads
/// leaves, so the others run on between, and the last leave closes the
/// table. Then open it again. True once S2 has closed.
fn end_step(h: &mut Held, generation: usize) -> bool {
    let key = h.owners[S2 as usize];
    let members = h.members[S2 as usize].clone();
    let Some(&tid) = members.last() else { return false };
    if !leave(h, S2, key, tid) {
        assert!(h.waits.thread(tid).is_none(), "end {generation}: thread {tid} left inside a call");
        return false;
    }
    let t = &h.tables[S2 as usize];
    assert!(!t.live && t.slots.iter().all(|s| s.is_none()), "end {generation}: S2 holds on");
    for tid in members {
        assert!(h.waits.thread(tid).is_none(), "end {generation}: thread {tid} still waits");
    }
    let bad = super::invariants::broken(h);
    assert!(bad.is_empty(), "end {generation}: {bad:?}");
    serve(h, S2, server_key(S2, generation));
    true
}

#[test]
fn grant_revoke_and_close_on_eight_threads_leave_no_copy_and_no_wait() {
    let held = Arc::new(Mutex::new(world()));
    let stop = Arc::new(AtomicBool::new(false));
    let busy = Arc::new(AtomicUsize::new(0));
    let closes = Arc::new(AtomicUsize::new(0));
    let mut threads = Vec::new();
    for u in 0..SENDERS {
        let (h, st) = (Arc::clone(&held), Arc::clone(&stop));
        threads.push(thread::spawn(move || {
            let mut n = u as u64;
            while !st.load(Ordering::Relaxed) {
                sender(&mut h.lock().unwrap(), u, n);
                n += 1;
            }
        }));
    }
    for s in [S1, S2] {
        for j in 0..RECEIVERS {
            let (h, st) = (Arc::clone(&held), Arc::clone(&stop));
            threads.push(thread::spawn(move || {
                let (mut waiting, mut n) = (false, 0u64);
                let mut mine = 0;
                while !st.load(Ordering::Relaxed) {
                    receiver(&mut h.lock().unwrap(), s, j, &mut mine, &mut waiting, n);
                    n += 1;
                }
                let mut g = h.lock().unwrap();
                let key = g.owners[s as usize];
                if waiting && g.members[s as usize].contains(&receiver_tid(s, j)) {
                    give_up(&mut g, s, key, receiver_tid(s, j));
                }
            }));
        }
    }
    {
        let (h, st, b, c) =
            (Arc::clone(&held), Arc::clone(&stop), Arc::clone(&busy), Arc::clone(&closes));
        threads.push(thread::spawn(move || {
            let mut generation = 1;
            while !st.load(Ordering::Relaxed) {
                let until = Instant::now() + Duration::from_millis(50);
                while !busy_now(&h.lock().unwrap()) && Instant::now() < until {
                    thread::yield_now();
                }
                if busy_now(&h.lock().unwrap()) {
                    b.fetch_add(1, Ordering::Relaxed);
                }
                // One leave per thread of S2 ends it: a bound, so a leave that
                // never closes the table fails here rather than spinning.
                let ended = (0..=RECEIVERS).any(|_| end_step(&mut h.lock().unwrap(), generation));
                assert!(ended, "end {generation}: S2 did not close once its threads left");
                c.fetch_add(1, Ordering::Relaxed);
                generation += 1;
                // Room for the threads of S2 to join it again before the next end.
                thread::sleep(Duration::from_micros(200));
            }
        }));
    }
    assert_eq!(threads.len(), 8);
    let mut loaded = 0;
    for r in 0..REVOKES {
        let until = Instant::now() + Duration::from_millis(50);
        while !landed(&held.lock().unwrap()) && Instant::now() < until {
            thread::yield_now();
        }
        let mut g = held.lock().unwrap();
        loaded += usize::from(landed(&g));
        run(&mut g, C, KC, Call::Revoke { slot: ROOT }).unwrap();
        assert!(g.tables[C as usize].slots[ROOT as usize].is_some(), "revoke {r}: the root stays");
        let left = copies(&g);
        assert!(left.is_empty(), "revoke {r}: {left:?} outlived it");
        let bad = super::invariants::broken(&g);
        assert!(bad.is_empty(), "revoke {r}: {bad:?}");
    }
    stop.store(true, Ordering::Relaxed);
    for t in threads {
        t.join().unwrap();
    }
    let bad = super::invariants::broken(&held.lock().unwrap());
    assert!(bad.is_empty(), "{bad:?}");
    assert!(loaded >= REVOKES * 5 / 6, "only {loaded} of {REVOKES} revokes found copies landed");
    let (busy, closes) = (busy.load(Ordering::Relaxed), closes.load(Ordering::Relaxed));
    assert!(closes >= 50, "only {closes} ends ran");
    assert!(busy >= closes * 5 / 6, "only {busy} of {closes} ends found a copy or a wait");
}
