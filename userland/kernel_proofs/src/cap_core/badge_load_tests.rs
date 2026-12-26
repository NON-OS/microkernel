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

//! A server tells its clients apart by badge, under load (core::step and
//! core::rendezvous under the one lock the kernel holds): eight client
//! processes each hold a copy of S's endpoint minted with a badge of their
//! own, and a copy of that copy; each sends numbered messages through one
//! or the other. Two threads of S receive, and its leader now and then
//! revokes a client's copy and mints it a new one with a new badge. Every
//! message arrives with the badge of the copy it was sent through, which
//! names its sender; a send a revoke cancelled never arrives; every message
//! its sender saw go arrives once; a copy keeps its badge; and a client
//! that mints from its badged copy is refused (AlreadyBadged) and given
//! nothing.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use super::core_rule::ipc::{Msg, MSG_WORDS, RIGHT_SEND};
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::rendezvous::{give_up, poll, receive, send, Now, Polled};
use super::core_rule::waits::Refused;
use super::core_rule::{Call, CapError, SlotRef, KIND_ENDPOINT};

const S: u32 = 1;
const KS: usize = 0x5A;
const CLIENTS: u32 = 8;
const EACH: u64 = 1_500;
const REMINTS: usize = 200;
/// S: its endpoint at 1, client i's badged copy at 10 + i. A client: the
/// copy S handed it at 1, its own copy of that at 2, a spare at 5.
const EP: u32 = 1;
const HANDED: u32 = 1;
const OWN: u32 = 2;
const SPARE: u32 = 5;

fn client(i: u32) -> u32 {
    2 + i
}
fn ckey(i: u32) -> usize {
    0xC00 + i as usize
}
fn ct(i: u32) -> u32 {
    100 + i
}
fn rt(j: u32) -> u32 {
    200 + j
}
/// The badge of client `i`'s copy in its `epoch`.
fn badge(i: u32, epoch: u64) -> u64 {
    (epoch << 8) | (u64::from(i) + 1)
}
fn badge_client(b: u64) -> u32 {
    ((b & 0xff) as u32).wrapping_sub(1)
}

fn msg(i: u32, seq: u64) -> Msg {
    let mut words = [0; MSG_WORDS];
    words[0] = u64::from(i);
    words[1] = seq;
    Msg { words, len: 16 }
}

struct World {
    h: Held,
    epoch: [u64; CLIENTS as usize],
    /// The badge of the copy each message went through, once it went.
    sent: HashMap<(u32, u64), u64>,
    cancelled: Vec<(u32, u64)>,
    got: HashMap<(u32, u64), u64>,
    refused_mints: usize,
    faults: Vec<String>,
}

/// S mints client `i` a copy with the badge of its epoch, at S's slot
/// 10 + i, and hands it a copy of that at its slot 1.
fn mint_for(w: &mut World, i: u32) {
    let at = 10 + i;
    let b = badge(i, w.epoch[i as usize]);
    run(&mut w.h, S, KS, Call::Mint { src: EP, dst: at, rights: RIGHT_SEND, badge: b }).unwrap();
    let mut k = w.h.tables[S as usize].slots[at as usize].unwrap();
    k.parent = Some(SlotRef { pid: S, handle: at });
    w.h.tables[client(i) as usize].slots[HANDED as usize] = Some(k);
    super::core_rule::links::rebuild(&mut w.h.tables);
}

fn world() -> World {
    let mut h = Held::new(0, 0);
    open(&mut h, S, KS, 1 << CLASS_IPC, 32);
    join(&mut h, S, KS, rt(0));
    join(&mut h, S, KS, rt(1));
    make(&mut h, S, KS, KIND_ENDPOINT, EP).unwrap();
    for i in 0..CLIENTS {
        open(&mut h, client(i), ckey(i), 1 << CLASS_IPC, 8);
        join(&mut h, client(i), ckey(i), ct(i));
    }
    let mut w = World {
        h,
        epoch: [0; CLIENTS as usize],
        sent: HashMap::new(),
        cancelled: Vec::new(),
        got: HashMap::new(),
        refused_mints: 0,
        faults: Vec::new(),
    };
    for i in 0..CLIENTS {
        mint_for(&mut w, i);
    }
    w
}

/// Client `i` sends message `seq` through its handed copy or its own, and
/// waits until it is taken or cancelled. Whether it went.
fn send_one(w: &Mutex<World>, i: u32, seq: u64) -> bool {
    let (c, k, t) = (client(i), ckey(i), ct(i));
    {
        let mut g = w.lock().unwrap();
        // Its own copy of the handed one, made again after a revoke.
        if g.h.tables[c as usize].slots[OWN as usize].is_none() {
            let _ = run(&mut g.h, c, k, Call::Copy { src: HANDED, dst: OWN, rights: RIGHT_SEND });
        }
        if seq % 97 == 0 {
            let other = badge(i, 9_999);
            let r = run(
                &mut g.h,
                c,
                k,
                Call::Mint { src: HANDED, dst: SPARE, rights: RIGHT_SEND, badge: other },
            );
            match r {
                Err(Refused::Cap(CapError::AlreadyBadged)) => g.refused_mints += 1,
                Err(Refused::Cap(CapError::Empty)) => {}
                other => {
                    g.faults.push(format!("client {i}: a mint from a badged copy gave {other:?}"))
                }
            }
            if g.h.tables[c as usize].slots[SPARE as usize].is_some() {
                g.faults.push(format!("client {i}: a refused mint left a capability"));
            }
        }
        let through = if seq % 2 == 0 { HANDED } else { OWN };
        let Some(cap) = g.h.tables[c as usize].slots[through as usize] else { return false };
        match send(&mut g.h, c, k, t, through, msg(i, seq), false, 0) {
            Ok(went) => {
                g.sent.insert((i, seq), cap.badge);
                if went.now != Now::Wait {
                    return true;
                }
            }
            Err(_) => return false,
        }
    }
    loop {
        {
            let mut g = w.lock().unwrap();
            match poll(&mut g.h, c, k, t) {
                Polled::Done(_) => return true,
                Polled::Cancelled => {
                    g.sent.remove(&(i, seq));
                    g.cancelled.push((i, seq));
                    return false;
                }
                Polled::Pending => {}
            }
        }
        thread::yield_now();
    }
}

fn took(g: &mut World, m: Msg, b: u64, j: u32) {
    let (i, seq) = (m.words[0] as u32, m.words[1]);
    if badge_client(b) != i {
        g.faults.push(format!(
            "receiver {j}: client {i}'s message {seq} came with the badge {b:#x} of client {}",
            badge_client(b)
        ));
    }
    match g.sent.get(&(i, seq)) {
        Some(&want) if want == b => {}
        want => {
            g.faults.push(format!("client {i} message {seq}: badge {b:#x}, sent through {want:?}"))
        }
    }
    if g.got.insert((i, seq), b).is_some() {
        g.faults.push(format!("client {i} message {seq} arrived twice"));
    }
}

fn receive_until(w: &Mutex<World>, j: u32, stop: &AtomicBool) {
    let t = rt(j);
    while !stop.load(Ordering::Relaxed) {
        let blocked = {
            let mut g = w.lock().unwrap();
            match receive(&mut g.h, S, KS, t, EP, 0).map(|w| w.now) {
                Ok(Now::Done(Some(got))) => {
                    took(&mut g, got.d.msg, got.d.badge, j);
                    false
                }
                Ok(Now::Wait) => true,
                other => {
                    g.faults.push(format!("receiver {j}: a receive gave {other:?}"));
                    false
                }
            }
        };
        if blocked {
            loop {
                let mut g = w.lock().unwrap();
                match poll(&mut g.h, S, KS, t) {
                    Polled::Done(Some(got)) => {
                        took(&mut g, got.d.msg, got.d.badge, j);
                        break;
                    }
                    Polled::Pending if stop.load(Ordering::Relaxed) => {
                        if let Polled::Done(Some(got)) = give_up(&mut g.h, S, KS, t) {
                            took(&mut g, got.d.msg, got.d.badge, j);
                        }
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
fn a_server_tells_eight_clients_apart_by_badge_through_revokes_and_mints() {
    let w = Arc::new(Mutex::new(world()));
    let stop = Arc::new(AtomicBool::new(false));
    let remints_done = Arc::new(AtomicBool::new(false));
    let receivers: Vec<_> = (0..2)
        .map(|j| {
            let (w, st) = (Arc::clone(&w), Arc::clone(&stop));
            thread::spawn(move || receive_until(&w, j, &st))
        })
        .collect();
    let clients: Vec<_> = (0..CLIENTS)
        .map(|i| {
            let (w, done) = (Arc::clone(&w), Arc::clone(&remints_done));
            thread::spawn(move || {
                // At least EACH messages, and on until the remints are
                // done, so they reach sends however the threads are run.
                let mut went = 0;
                let mut seq = 0;
                while seq < EACH || !done.load(Ordering::Relaxed) {
                    went += usize::from(send_one(&w, i, seq));
                    seq += 1;
                }
                went
            })
        })
        .collect();
    // S's leader revokes a client's copy now and then and mints it a new
    // one with a new badge.
    for r in 0..REMINTS {
        thread::sleep(Duration::from_micros(500));
        let mut g = w.lock().unwrap();
        let i = (r % CLIENTS as usize) as u32;
        let at = 10 + i;
        run(&mut g.h, S, KS, Call::Revoke { slot: at }).unwrap();
        let c = client(i) as usize;
        if g.h.tables[c].slots[HANDED as usize].is_some()
            || g.h.tables[c].slots[OWN as usize].is_some()
        {
            g.faults.push(format!("remint {r}: client {i} kept a copy of a revoked badge"));
        }
        run(&mut g.h, S, KS, Call::Delete { slot: at }).unwrap();
        g.epoch[i as usize] += 1;
        mint_for(&mut g, i);
    }
    remints_done.store(true, Ordering::Relaxed);
    let went: usize = clients.into_iter().map(|t| t.join().unwrap()).sum();
    // Every message that went is taken before the receivers stop.
    loop {
        if w.lock().unwrap().got.len() >= went {
            break;
        }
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
    for c in &g.cancelled {
        assert!(!g.got.contains_key(c), "{c:?} was cancelled by a revoke, yet arrived");
    }
    assert!(g.refused_mints > 0, "no mint from a badged copy was tried");
    let epochs: std::collections::HashSet<u64> = g.got.values().map(|b| b >> 8).collect();
    assert!(epochs.len() > 1, "every message came under one badge: the remints reached no send");
    let bad = super::invariants::broken(&g.h);
    assert!(bad.is_empty(), "{bad:?}");
}
