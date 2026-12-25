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

//! Every object call from random tables with the kernel heap nearly full,
//! as the kernel runs it (capabilities::calls and ::held: the room a call
//! needs first, then the call, under the one lock). Each call runs with a
//! random few bytes left, from none to a page, every table of the world cut
//! to its length first so a call that grows one must allocate. Each call
//! either runs, or is refused for want of memory (ENOMEM) and leaves the
//! world exactly as it was, or is refused by the core with an errno the
//! kernel defines and leaves the world as it was too. The invariants hold
//! after every call, and once each world is freed every byte is back. An
//! allocation the room did not cover ends the kernel; here it ends the
//! child process the walk runs in, and the parent names the last call.

use std::process::Command;

use super::core_rule::ipc::{Msg, RIGHT_GRANT, RIGHT_RECV, RIGHT_SEND};
use super::core_rule::life::{empties, open, run, Held};
use super::core_rule::look::identify;
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::notice::{released, signal, wait};
use super::core_rule::rendezvous::{give_up, poll, receive, reply, send};
use super::core_rule::room::{room, room_join, room_open, room_wait, room_woken};
use super::core_rule::waits::Refused;
use super::core_rule::{Call, Handle, Pid};
use super::low_memory_tests::tight;
use crate::proofs::proofs_4::ipc_wipe::watch::{live_bytes, with_heap_left};

#[path = "../../../../src/syscall/microkernel/capability/errno_of.rs"]
mod errno_of;

const ENV: &str = "NONOS_LOW_MEMORY_WALK";
const ERRNOS: &str = include_str!("../../../../src/syscall/microkernel/errnos.rs");
/// The errno the capability calls alone answer, kept beside their map.
const ERRNO_OF: &str = include_str!("../../../../src/syscall/microkernel/capability/errno_of.rs");
const ERRNO_NOMEM: i64 = -12;
const SEEDS: u64 = 10;
const STEPS: usize = 600;
const PIDS: [Pid; 3] = [1, 2, 3];
const SLOTS: usize = 12;

fn key(p: Pid) -> usize {
    0x2000 * p as usize
}

struct Rng(u64);

impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// What a call came to; the errno of a refusal is found with no allocation.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Came {
    Ran,
    NoMemory,
    Refused(i64),
}

fn by<T>(r: Result<T, Refused>) -> Came {
    r.map_or_else(|e| Came::Refused(errno_of::refused(e)), |_| Came::Ran)
}

/// Every part of the world a call can change, written out: two worlds
/// that give the same are the same to every later call. A waiter list
/// left empty and the length of a table kept by pid are not told apart.
pub(super) fn print(h: &Held) -> String {
    let i = &h.ipc;
    let w = &h.waits;
    let o = &h.objects;
    let notes: Vec<_> = w.note.iter().enumerate().filter(|(_, v)| !v.is_empty()).collect();
    let tables: Vec<_> =
        h.tables.iter().map(|t| (t.live, t.mask, t.slots.clone(), t.links.clone())).collect();
    format!(
        "{tables:?}|{:?}|{:?}|{:?}{:?}{:?}{:?}|{:?}{:?}|{:?}{:?}{:?}{:?}{notes:?}|{:?}{:?}{:?}{:?}{:?}{:?}|{:?}",
        h.owners,
        h.members,
        o.gen,
        o.kind,
        o.used,
        o.free,
        h.quota.count,
        h.quota.maker,
        w.actor,
        w.taken,
        w.landed,
        w.via,
        i.th,
        i.space,
        i.next,
        i.queues,
        i.inbox,
        i.reply_to,
        h.notes.word,
    )
}

fn world(r: &mut Rng) -> Held {
    let mut h = Held::new(0, 0);
    for p in PIDS {
        open(&mut h, p, key(p), 1 << CLASS_IPC, SLOTS);
        for t in 0..3 {
            join(&mut h, p, key(p), 10 * p + t);
        }
    }
    for _ in 0..10 {
        let p = PIDS[r.next(PIDS.len())];
        let _ = make(&mut h, p, key(p), [3, 4][r.next(2)], 1 + r.next(SLOTS - 1) as Handle);
    }
    for _ in 0..30 {
        let (p, q) = (PIDS[r.next(3)], PIDS[r.next(3)]);
        let (a, b) = (1 + r.next(SLOTS - 1) as Handle, 1 + r.next(SLOTS - 1) as Handle);
        if let Some(mut k) = h.tables[p as usize].slots[a as usize] {
            if q != p && h.tables[q as usize].slots[b as usize].is_none() {
                k.parent = None;
                k.rights = [RIGHT_SEND, RIGHT_RECV, RIGHT_SEND | RIGHT_GRANT, 0b111][r.next(4)];
                h.tables[q as usize].slots[b as usize] = Some(k);
            }
        }
    }
    super::core_rule::links::rebuild(&mut h.tables);
    h
}

/// One call by a random caller on random arguments, as the kernel runs it.
fn call(h: &mut Held, r: &mut Rng, pick: usize) -> (&'static str, Came) {
    // Nine calls in ten by a thread of an open process, on a handle that
    // holds a capability; the rest by anyone on anything. Processes 4 to 6
    // and threads 3 to 5 of each are opened and joined by the walk.
    // No allocation here: the heap is held to the bytes the call may use.
    let (mut open_ones, mut opened) = ([0 as Pid; 6], 0);
    for q in 1..=6 {
        if h.owned(q, key(q)) {
            open_ones[opened] = q;
            opened += 1;
        }
    }
    let anyone = r.next(10) == 0 || opened == 0;
    let p = if anyone { 1 + r.next(6) as Pid } else { open_ones[r.next(opened)] };
    let k = key(p);
    let tid = match h.members.get(p as usize) {
        Some(m) if !anyone && !m.is_empty() => m[r.next(m.len())],
        _ => 10 * p + r.next(6) as Pid,
    };
    let (mut held, mut holds) = ([0 as Handle; SLOTS], 0);
    if let Some(t) = h.tables.get(p as usize) {
        for i in 1..t.slots.len().min(SLOTS) {
            if t.slots[i].is_some() {
                held[holds] = i as Handle;
                holds += 1;
            }
        }
    }
    let at = |r: &mut Rng| {
        if anyone || holds == 0 || r.next(3) == 0 {
            r.next(SLOTS + 1) as Handle
        } else {
            held[r.next(holds)]
        }
    };
    let a = at(r);
    let b = at(r);
    let rights = [RIGHT_SEND, RIGHT_RECV, RIGHT_GRANT, 0b111][r.next(4)];
    let msg = Msg::EMPTY;
    let mut step = |h: &mut Held, c: Call| {
        if empties(c) && !room_woken(h) {
            return Came::NoMemory;
        }
        let done = by(run(h, p, k, c));
        if done == Came::Ran && empties(c) {
            drop(released(h));
        }
        done
    };
    match pick {
        0 => ("new", {
            if !room(h, p) {
                Came::NoMemory
            } else {
                make(h, p, k, [3, 4][r.next(2)], a)
                    .map_or_else(|e| Came::Refused(errno_of::make(e)), |_| Came::Ran)
            }
        }),
        1 => ("copy", step(h, Call::Copy { src: a, dst: b, rights })),
        2 => ("mint", step(h, Call::Mint { src: a, dst: b, rights, badge: 1 + b as u64 })),
        3 => ("move", step(h, Call::Move { src: a, dst: b })),
        4 => ("delete", step(h, Call::Delete { slot: a })),
        5 => ("revoke", step(h, Call::Revoke { slot: a })),
        6 => (
            "identify",
            identify(h, p, k, a).map_or_else(|e| Came::Refused(errno_of::cap(e)), |_| Came::Ran),
        ),
        7 => ("send", by(send(h, p, k, tid, a, msg, false, 0))),
        8 => ("send_cap", by(send(h, p, k, tid, a, msg, false, b))),
        9 => ("call", by(send(h, p, k, tid, a, msg, true, 0))),
        10 => ("receive", by(receive(h, p, k, tid, a, b))),
        11 => ("reply", by(reply(h, p, k, tid, msg))),
        12 => ("signal", by(signal(h, p, k, tid, a, 1 << r.next(4)))),
        13 => ("wait", {
            if !room_wait(h, p, tid, a) {
                Came::NoMemory
            } else {
                by(wait(h, p, k, tid, a, r.next(2) == 0))
            }
        }),
        14 => ("poll", {
            let _ = poll(h, p, k, tid);
            Came::Ran
        }),
        15 => ("give_up", {
            let _ = give_up(h, p, k, tid);
            Came::Ran
        }),
        16 => ("open", {
            // As at a spawn: only a process whose table is not open.
            let q = 4 + r.next(3) as Pid;
            if h.tables.get(q as usize).is_some_and(|t| t.live) {
                Came::Ran
            } else if !room_open(h, q, SLOTS) {
                Came::NoMemory
            } else {
                open(h, q, key(q), 1 << CLASS_IPC, SLOTS);
                Came::Ran
            }
        }),
        _ => ("join", {
            // As at a thread start: a new thread of a process that is open.
            let t = 10 * p + 3 + r.next(3) as Pid;
            if !h.owned(p, k) || h.members[p as usize].contains(&t) {
                Came::Ran
            } else if !room_join(h, p, t) {
                Came::NoMemory
            } else {
                join(h, p, k, t);
                Came::Ran
            }
        }),
    }
}

/// The bytes left for one call: none, a few, up to a page, or no limit.
fn left(r: &mut Rng) -> usize {
    match r.next(4) {
        0 => 0,
        1 => 8 * r.next(16),
        2 => 8 * r.next(512),
        _ => usize::MAX / 2,
    }
}

fn defined(errno: i64) -> bool {
    let line = format!(": i64 = {errno};");
    let named =
        |l: &str| l.starts_with("pub const ERRNO_") || l.starts_with("pub(super) const ERRNO_");
    ERRNOS.lines().chain(ERRNO_OF.lines()).any(|l| named(l.trim()) && l.ends_with(&line))
}

/// The walk, in its own process: run by the test below.
#[test]
fn one_low_memory_walk() {
    if std::env::var(ENV).is_err() {
        return;
    }
    let start = live_bytes();
    let (mut ran, mut short, mut refused) = (0, 0, 0);
    for seed in 1..=SEEDS {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut h = world(&mut r);
        for n in 0..STEPS {
            // A wait is picked four times as often: only one that lists
            // its thread grows a list, and most find bits or no right.
            let pick = match r.next(21) {
                18.. => 13,
                n => n,
            };
            // One call in four is tried from no bytes up, eight at a time,
            // until it runs: so it also runs with the least it needs.
            let scan = r.next(4) == 0;
            let mut budget = if scan { 0 } else { left(&mut r) };
            let seed_of_call = r.0;
            loop {
                tight(&mut h);
                let before = print(&h);
                let mut r2 = Rng(seed_of_call);
                println!("CALL seed {seed} step {n} pick {pick} left {budget}");
                let (name, came) = with_heap_left(budget, || call(&mut h, &mut r2, pick));
                let bad = super::invariants::broken(&h);
                assert!(bad.is_empty(), "{name} seed {seed} step {n}: {bad:?}");
                match came {
                    Came::Ran => ran += 1,
                    Came::NoMemory => {
                        short += 1;
                        assert_eq!(
                            print(&h),
                            before,
                            "{name} seed {seed} step {n}: ENOMEM changed the world"
                        );
                        assert!(defined(ERRNO_NOMEM));
                    }
                    Came::Refused(e) => {
                        refused += 1;
                        assert!(
                            defined(e),
                            "{name} seed {seed} step {n}: {e} is no errno the kernel defines"
                        );
                        assert_eq!(
                            print(&h),
                            before,
                            "{name} seed {seed} step {n}: a refusal changed the world"
                        );
                    }
                }
                if !(scan && came == Came::NoMemory) {
                    r = r2;
                    break;
                }
                budget += 8;
                assert!(budget <= 1 << 16, "{name} seed {seed} step {n}: no room in 64 KiB");
            }
        }
        drop(h);
        assert_eq!(live_bytes(), start, "seed {seed}: the world kept bytes after it was freed");
    }
    println!("WALK DONE ran {ran} nomem {short} refused {refused}");
}

#[test]
fn every_call_from_random_tables_with_little_memory_refuses_plainly_and_leaks_nothing() {
    let me = std::env::current_exe().unwrap();
    let path = module_path!().split_once("::").unwrap().1;
    let test = format!("{path}::one_low_memory_walk");
    let out = Command::new(&me)
        .args([test.as_str(), "--exact", "--nocapture", "--test-threads=1"])
        .env(ENV, "1")
        .output()
        .unwrap();
    let text =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    let last = text.lines().filter(|l| l.starts_with("CALL ")).next_back().unwrap_or("none");
    assert!(out.status.success(), "the walk ended at {last}:\n{}", tail(&text));
    let done = text.lines().find_map(|l| l.strip_prefix("WALK DONE ")).expect("the walk ran");
    let count = |what: &str| -> usize {
        let mut it = done.split(' ');
        while let Some(w) = it.next() {
            if w == what {
                return it.next().and_then(|n| n.parse().ok()).unwrap_or(0);
            }
        }
        0
    };
    assert!(count("nomem") >= 20 * SEEDS as usize, "too few calls short of memory: {done}");
    assert!(count("ran") >= 120 * SEEDS as usize, "too few calls ran: {done}");
    assert!(count("refused") >= 60 * SEEDS as usize, "too few calls refused: {done}");
}

fn tail(text: &str) -> String {
    let lines: Vec<_> = text.lines().filter(|l| !l.starts_with("CALL ")).collect();
    lines[lines.len().saturating_sub(20)..].join("\n")
}
