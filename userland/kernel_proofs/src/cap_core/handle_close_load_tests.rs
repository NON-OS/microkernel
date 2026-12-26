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

//! A handle closed while its own process sends through it, on eight
//! threads (core::step and core::rendezvous under the one lock the kernel
//! holds): six threads of C send numbered messages through C's slot 1,
//! and C's leader closes that slot again and again, putting in its place a
//! copy of the other of S's two endpoints, so the same handle names one
//! endpoint, then the other. One thread of S receives on each. Every
//! message reaches the endpoint the handle named when it was sent; a send
//! blocked when the handle was closed is cancelled, never taken from the
//! queue later; a send
//! through the empty slot is refused (Empty); every message its sender saw
//! go arrives once; and the state is whole at every close.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::core_rule::ipc::{IpcError, Msg, MSG_WORDS, RIGHT_SEND};
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::rendezvous::{give_up, poll, receive, send, Now, Polled};
use super::core_rule::waits::Refused;
use super::core_rule::{Call, SlotRef, KIND_ENDPOINT};

const C: u32 = 1;
const KC: usize = 0xC1;
const S: u32 = 2;
const KS: usize = 0x52;
const SENDERS: u32 = 6;
const CLOSES: usize = 400;
/// C sends through its slot 1. S: its endpoints at 1 and 2.
const H: u32 = 1;

fn sender(u: u32) -> u32 {
    100 + u
}
/// S's receiver on its endpoint at `e` (1 or 2).
fn receiver(e: u32) -> u32 {
    200 + e
}

fn msg(u: u32, seq: u64, epoch: u64) -> Msg {
    let mut words = [0; MSG_WORDS];
    words[0] = u64::from(u);
    words[1] = seq;
    words[2] = epoch;
    Msg { words, len: 24 }
}

struct World {
    h: Held,
    /// How many times C's handle was closed; the endpoint of S (1 or 2)
    /// it names in each epoch.
    epoch: u64,
    names: Vec<u32>,
    sent: HashSet<(u32, u64)>,
    got: HashMap<(u32, u64), u32>,
    cancelled: usize,
    refused: usize,
    faults: Vec<String>,
}

/// C's handle now names S's endpoint `e`.
fn point(h: &mut Held, e: u32) {
    let mut k = h.tables[S as usize].slots[e as usize].unwrap();
    k.rights = RIGHT_SEND;
    k.parent = Some(SlotRef { pid: S, handle: e });
    h.tables[C as usize].slots[H as usize] = Some(k);
    super::core_rule::links::rebuild(&mut h.tables);
}

fn world() -> World {
    let mut h = Held::new(0, 0);
    open(&mut h, C, KC, 1 << CLASS_IPC, 8);
    open(&mut h, S, KS, 1 << CLASS_IPC, 8);
    for u in 0..SENDERS {
        join(&mut h, C, KC, sender(u));
    }
    for e in [1, 2] {
        join(&mut h, S, KS, receiver(e));
        make(&mut h, S, KS, KIND_ENDPOINT, e).unwrap();
    }
    point(&mut h, 1);
    World {
        h,
        epoch: 0,
        names: vec![1],
        sent: HashSet::new(),
        got: HashMap::new(),
        cancelled: 0,
        refused: 0,
        faults: Vec::new(),
    }
}

/// Sender `u` sends message `seq` through C's handle and waits until it
/// is taken or cancelled. Whether it went.
fn send_one(w: &Mutex<World>, u: u32, seq: u64) -> bool {
    let t = sender(u);
    {
        let mut g = w.lock().unwrap();
        let epoch = g.epoch;
        match send(&mut g.h, C, KC, t, H, msg(u, seq, epoch), false, 0) {
            Ok(went) => {
                g.sent.insert((u, seq));
                if went.now != Now::Wait {
                    return true;
                }
            }
            Err(Refused::Ipc(IpcError::Empty)) => {
                g.refused += 1;
                return false;
            }
            Err(e) => {
                g.faults.push(format!("sender {u}: a send through the handle gave {e:?}"));
                return false;
            }
        }
    }
    loop {
        {
            let mut g = w.lock().unwrap();
            match poll(&mut g.h, C, KC, t) {
                Polled::Done(_) => return true,
                Polled::Cancelled => {
                    g.sent.remove(&(u, seq));
                    g.cancelled += 1;
                    return false;
                }
                Polled::Pending => {}
            }
        }
        thread::yield_now();
    }
}

/// A message receiver `e` took: sent while the handle named `e`.
fn took(g: &mut World, m: Msg, e: u32) {
    let (u, seq, epoch) = (m.words[0] as u32, m.words[1], m.words[2]);
    match g.names.get(epoch as usize) {
        Some(&named) if named == e => {}
        named => g.faults.push(format!("sender {u} message {seq}, sent through the handle in epoch {epoch} (naming {named:?}), reached endpoint {e}")),
    }
    if g.got.insert((u, seq), e).is_some() {
        g.faults.push(format!("sender {u} message {seq} arrived twice"));
    }
}

fn receive_on(w: &Mutex<World>, e: u32, stop: &AtomicBool) {
    let t = receiver(e);
    loop {
        let blocked = {
            let mut g = w.lock().unwrap();
            match receive(&mut g.h, S, KS, t, e, 0).map(|w| w.now) {
                Ok(Now::Done(Some(got))) => {
                    // Taken off the queue: its sender was blocked, so the
                    // handle it went through is the one open now; one
                    // blocked through a closed handle was cancelled.
                    let epoch = got.d.msg.words[2];
                    if epoch != g.epoch {
                        g.faults.push(format!("receiver {e} took a send blocked through the handle of epoch {epoch}, closed since"));
                    }
                    took(&mut g, got.d.msg, e);
                    false
                }
                Ok(Now::Wait) => true,
                other => {
                    g.faults.push(format!("receiver {e}: a receive gave {other:?}"));
                    false
                }
            }
        };
        if blocked {
            loop {
                let mut g = w.lock().unwrap();
                match poll(&mut g.h, S, KS, t) {
                    Polled::Done(Some(got)) => {
                        took(&mut g, got.d.msg, e);
                        break;
                    }
                    Polled::Pending if stop.load(Ordering::Relaxed) => {
                        if let Polled::Done(Some(got)) = give_up(&mut g.h, S, KS, t) {
                            took(&mut g, got.d.msg, e);
                        }
                        return;
                    }
                    Polled::Pending => {}
                    p => {
                        g.faults.push(format!("receiver {e}: its receive ended {p:?}"));
                        break;
                    }
                }
                drop(g);
                thread::yield_now();
            }
        }
        if stop.load(Ordering::Relaxed) {
            return;
        }
    }
}

#[test]
fn a_handle_closed_under_its_senders_is_never_used_after_the_close() {
    let w = Arc::new(Mutex::new(world()));
    let stop = Arc::new(AtomicBool::new(false));
    let closes_done = Arc::new(AtomicBool::new(false));
    let receivers: Vec<_> = [1, 2]
        .into_iter()
        .map(|e| {
            let (w, st) = (Arc::clone(&w), Arc::clone(&stop));
            thread::spawn(move || receive_on(&w, e, &st))
        })
        .collect();
    let senders: Vec<_> = (0..SENDERS)
        .map(|u| {
            let (w, done) = (Arc::clone(&w), Arc::clone(&closes_done));
            thread::spawn(move || {
                let mut went = 0;
                let mut seq = 0;
                while !done.load(Ordering::Relaxed) {
                    went += usize::from(send_one(&w, u, seq));
                    seq += 1;
                }
                went
            })
        })
        .collect();
    // C's leader: close the handle, now and then leave it empty a while,
    // then put the other endpoint in its place; at least CLOSES times, and
    // on, within twenty seconds, until a close has found a send waiting and
    // a send has found the handle empty, however the threads are run.
    let until = Instant::now() + Duration::from_secs(20);
    let mut r = 0;
    loop {
        {
            let g = w.lock().unwrap();
            let enough = g.cancelled > 0 && g.refused > 0;
            if r >= CLOSES && (enough || Instant::now() > until) {
                break;
            }
        }
        thread::sleep(Duration::from_micros(200));
        let mut g = w.lock().unwrap();
        run(&mut g.h, C, KC, Call::Delete { slot: H }).unwrap();
        g.epoch += 1;
        let next = if g.names.last() == Some(&1) { 2 } else { 1 };
        if r % 5 == 0 {
            // Empty for an epoch: sends are refused.
            g.names.push(0);
            drop(g);
            thread::sleep(Duration::from_micros(200));
            g = w.lock().unwrap();
            g.epoch += 1;
        }
        g.names.push(next);
        point(&mut g.h, next);
        let bad = super::invariants::broken(&g.h);
        if !bad.is_empty() {
            g.faults.push(format!("close {r}: {bad:?}"));
        }
        r += 1;
    }
    closes_done.store(true, Ordering::Relaxed);
    let went: usize = senders.into_iter().map(|t| t.join().unwrap()).sum();
    let until = Instant::now() + Duration::from_secs(20);
    while w.lock().unwrap().got.len() < went && Instant::now() < until {
        thread::sleep(Duration::from_millis(1));
    }
    stop.store(true, Ordering::Relaxed);
    for t in receivers {
        t.join().unwrap();
    }
    let g = w.lock().unwrap();
    assert!(
        g.faults.is_empty(),
        "{} faults, the first: {:?}",
        g.faults.len(),
        &g.faults[..g.faults.len().min(5)]
    );
    assert_eq!(g.got.len(), went, "messages that went and arrived");
    for k in g.got.keys() {
        assert!(g.sent.contains(k), "{k:?} arrived, its sender told it was cancelled");
    }
    assert!(g.cancelled > 0, "no close found a send waiting");
    assert!(g.refused > 0, "no send found the handle empty");
    let reached: HashSet<u32> = g.got.values().copied().collect();
    assert_eq!(reached.len(), 2, "messages reached only {reached:?}");
}
