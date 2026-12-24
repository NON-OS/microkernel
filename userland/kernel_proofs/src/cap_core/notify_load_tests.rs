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

//! A notification under load (core::notice under the one lock the kernel
//! holds, each waiter asleep until a signal names it to wake, as
//! capabilities::calls sleeps it): eight threads of P signal P's
//! notification, each its own bit and again only once a waiter has taken
//! it, and four threads of P wait on it, each looking again only when it
//! was woken. Every signal is taken exactly once, by one wait; no wait
//! takes a bit no one signalled; every thread listed when a signal lands
//! is among those it wakes and is listed no more; a wait that finds
//! nothing leaves its thread listed; and the waiters drain every signal,
//! so no wake was lost.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::core_rule::ipc::ix;
use super::core_rule::life::{open, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::notice::{signal, wait};
use super::core_rule::KIND_NOTIFICATION;

const P: u32 = 1;
const KP: usize = 0x71;
const SIGNALLERS: u32 = 8;
const WAITERS: u32 = 4;
const EACH: u64 = 2_000;
const NOTE: u32 = 1;

fn signaller(u: u32) -> u32 {
    100 + u
}
fn waiter(j: u32) -> u32 {
    200 + j
}

struct World {
    h: Held,
    /// The bits signalled and not yet taken.
    outstanding: u64,
    signalled: [u64; SIGNALLERS as usize],
    taken: [u64; SIGNALLERS as usize],
    /// Each waiter, woken since it last looked.
    woken: [bool; WAITERS as usize],
    faults: Vec<String>,
}

impl World {
    fn listed(&self) -> Vec<u32> {
        let i = ix(self.h.tables[P as usize].slots[NOTE as usize].unwrap().object);
        self.h.waits.note.get(i).cloned().unwrap_or_default()
    }
}

fn world() -> World {
    let mut h = Held::new(0, 0);
    open(&mut h, P, KP, 1 << CLASS_IPC, 8);
    for u in 0..SIGNALLERS {
        join(&mut h, P, KP, signaller(u));
    }
    for j in 0..WAITERS {
        join(&mut h, P, KP, waiter(j));
    }
    make(&mut h, P, KP, KIND_NOTIFICATION, NOTE).unwrap();
    World {
        h,
        outstanding: 0,
        signalled: [0; SIGNALLERS as usize],
        taken: [0; SIGNALLERS as usize],
        woken: [true; WAITERS as usize],
        faults: Vec::new(),
    }
}

/// Signaller `u`: its bit, again once taken.
fn signal_all(w: &Mutex<World>, u: u32, until: Instant) {
    let bit = 1u64 << u;
    let mut n = 0;
    while n < EACH && Instant::now() < until {
        {
            let mut g = w.lock().unwrap();
            if g.outstanding & bit == 0 {
                let before = g.listed();
                match signal(&mut g.h, P, KP, signaller(u), NOTE, bit) {
                    Ok(woken) => {
                        g.outstanding |= bit;
                        g.signalled[u as usize] += 1;
                        n += 1;
                        for t in &before {
                            if !woken.contains(t) {
                                g.faults.push(format!(
                                    "signaller {u}: thread {t} was listed and not woken"
                                ));
                            }
                        }
                        for t in woken {
                            if let Some(j) = (0..WAITERS).find(|&j| waiter(j) == t) {
                                g.woken[j as usize] = true;
                            }
                        }
                        if !g.listed().is_empty() {
                            g.faults.push(format!(
                                "signaller {u}: threads still listed after a signal"
                            ));
                        }
                    }
                    Err(e) => g.faults.push(format!("signaller {u}: the signal refused {e:?}")),
                }
            }
        }
        thread::yield_now();
    }
}

/// Waiter `j`: looks only once woken, takes what is pending, and lists
/// itself when there is nothing.
fn wait_all(w: &Mutex<World>, j: u32, stop: &AtomicBool) {
    let t = waiter(j);
    while !stop.load(Ordering::Relaxed) {
        {
            let mut g = w.lock().unwrap();
            if g.woken[j as usize] {
                g.woken[j as usize] = false;
                match wait(&mut g.h, P, KP, t, NOTE, true) {
                    Ok(0) => {
                        if !g.listed().contains(&t) {
                            g.faults.push(format!(
                                "waiter {j}: a wait that found nothing left it unlisted"
                            ));
                        }
                    }
                    Ok(bits) => {
                        let out = g.outstanding;
                        if bits & !out != 0 {
                            g.faults
                                .push(format!("waiter {j}: took {bits:#x}, signalled {out:#x}"));
                        }
                        g.outstanding &= !bits;
                        for u in 0..SIGNALLERS {
                            if bits >> u & 1 == 1 {
                                g.taken[u as usize] += 1;
                            }
                        }
                        // It took something: it looks again at once.
                        g.woken[j as usize] = true;
                    }
                    Err(e) => g.faults.push(format!("waiter {j}: a wait refused {e:?}")),
                }
            }
        }
        thread::yield_now();
    }
    w.lock().unwrap().h.waits.unlist(t);
}

#[test]
fn every_signal_is_taken_once_and_no_listed_waiter_misses_its_wake() {
    let w = Arc::new(Mutex::new(world()));
    let stop = Arc::new(AtomicBool::new(false));
    let until = Instant::now() + Duration::from_secs(20);
    let waiters: Vec<_> = (0..WAITERS)
        .map(|j| {
            let (w, st) = (Arc::clone(&w), Arc::clone(&stop));
            thread::spawn(move || wait_all(&w, j, &st))
        })
        .collect();
    let signallers: Vec<_> = (0..SIGNALLERS)
        .map(|u| {
            let w = Arc::clone(&w);
            thread::spawn(move || signal_all(&w, u, until))
        })
        .collect();
    for t in signallers {
        t.join().unwrap();
    }
    // The waiters drain what is left; a lost wake leaves bits here.
    while w.lock().unwrap().outstanding != 0 && Instant::now() < until {
        thread::sleep(Duration::from_millis(1));
    }
    stop.store(true, Ordering::Relaxed);
    for t in waiters {
        t.join().unwrap();
    }
    let g = w.lock().unwrap();
    assert!(
        g.faults.is_empty(),
        "{} faults, the first: {:?}",
        g.faults.len(),
        &g.faults[..g.faults.len().min(5)]
    );
    assert_eq!(g.outstanding, 0, "signals no waiter took: a wake was lost");
    for u in 0..SIGNALLERS as usize {
        assert_eq!(g.signalled[u], EACH, "signaller {u} did not finish in time: a wake was lost");
        assert_eq!(g.taken[u], g.signalled[u], "signaller {u}: signals and takes");
    }
    let bad = super::invariants::broken(&g.h);
    assert!(bad.is_empty(), "{bad:?}");
}
