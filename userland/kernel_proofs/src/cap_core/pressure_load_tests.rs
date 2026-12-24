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

//! Every create call with the heap nearly full, on one thread and on eight
//! at once (core::make, a copy or mint through core::life::run, opening a
//! table and joining one, each after the room the kernel takes for it in
//! capabilities::calls and ::held, all under the one lock). Each thread
//! has a heap of its own a few bytes from full, and each try finds, to
//! eight bytes, the least the call runs with; before each, every table of
//! the world is cut to its length, so a call that grows one must allocate,
//! or the room it takes is already taken, so what it allocates for a
//! moment (the scratch table of a sweep, a new table) is all it needs.
//! Each call either runs, or is refused for want of memory (ENOMEM) and
//! leaves the world exactly as it was, nothing half made; with more memory
//! it runs. At the end the counts
//! are what they were, and once the world is freed every byte any thread
//! took is back. An allocation the room did not cover ends the process
//! the run is in; the parent names how many threads it ran on.

use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;

use super::core_rule::ipc::RIGHT_SEND;
use super::core_rule::life::{close, open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::{join, leave};
use super::core_rule::room::{room, room_join, room_open};
use super::core_rule::waits::Refused;
use super::core_rule::{Call, Cap, KIND_ENDPOINT, KIND_NOTIFICATION};
use super::low_memory_tests::tight;
use crate::proofs::proofs_4::ipc_wipe::watch::{live_bytes, with_heap_left};

const ENV: &str = "NONOS_PRESSURE_WORKERS";
const TRIES: usize = 240;
const IPC: u64 = 1 << CLASS_IPC;
/// Worker `w`'s process holds its notification at 1, its endpoint at 2;
/// what a call makes goes in 3.
const NOTE: u32 = 1;
const EP: u32 = 2;
const MADE: u32 = 3;

fn p(w: u32) -> u32 {
    1 + w
}
fn key(w: u32) -> usize {
    0x7000 + w as usize
}
fn leader(w: u32) -> u32 {
    100 + w
}
/// A table worker `w` opens and closes, and a thread it joins and leaves.
fn other(w: u32) -> u32 {
    40 + w
}
fn joiner(w: u32) -> u32 {
    300 + w
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Create {
    Endpoint,
    Notification,
    Copy,
    Mint,
    Open,
    Join,
}

const CREATES: [Create; 6] = [
    Create::Endpoint,
    Create::Notification,
    Create::Copy,
    Create::Mint,
    Create::Open,
    Create::Join,
];

#[derive(Debug, PartialEq)]
enum Came {
    Ran,
    NoMemory,
}

fn world(workers: u32) -> Held {
    let mut h = Held::new(0, 0);
    for w in 0..workers {
        open(&mut h, p(w), key(w), IPC, 8);
        join(&mut h, p(w), key(w), leader(w));
        make(&mut h, p(w), key(w), KIND_NOTIFICATION, NOTE).unwrap();
        make(&mut h, p(w), key(w), KIND_ENDPOINT, EP).unwrap();
    }
    h
}

/// Everything a call refused for want of memory must leave as it was.
fn state(h: &Held) -> String {
    let (o, i, w) = (&h.objects, &h.ipc, &h.waits);
    format!(
        "{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{}",
        h.tables.iter().map(|t| (&t.slots, t.mask)).collect::<Vec<_>>(),
        h.owners,
        h.members,
        o.gen,
        o.kind,
        o.used,
        o.free,
        h.quota.count,
        h.quota.maker,
        h.notes.word,
        i.th,
        i.space,
        i.next,
        i.queues,
        i.inbox,
        i.reply_to,
        w.actor,
        w.taken,
        w.landed,
        w.via,
        w.note,
        h.clock,
    )
}

/// The create call `c` by worker `w`, as the kernel makes it: the room
/// first, then the call.
fn create(h: &mut Held, w: u32, c: Create) -> Came {
    let (g, k) = (p(w), key(w));
    let all = h.tables[g as usize].slots[NOTE as usize].map_or(0, |k: Cap| k.rights);
    let ran = |r: Result<(), Refused>| {
        r.expect("a create call was refused for another reason than memory");
        Came::Ran
    };
    match c {
        Create::Endpoint | Create::Notification if !room(h, g) => Came::NoMemory,
        Create::Endpoint => {
            ran(make(h, g, k, KIND_ENDPOINT, MADE).map(drop).map_err(|_| Refused::Busy))
        }
        Create::Notification => {
            ran(make(h, g, k, KIND_NOTIFICATION, MADE).map(drop).map_err(|_| Refused::Busy))
        }
        Create::Copy => ran(run(h, g, k, Call::Copy { src: NOTE, dst: MADE, rights: all })),
        Create::Mint => {
            ran(run(h, g, k, Call::Mint { src: EP, dst: MADE, rights: RIGHT_SEND, badge: 9 }))
        }
        Create::Open if !room_open(h, other(w), 8) => Came::NoMemory,
        Create::Open => {
            open(h, other(w), key(w) + 1, IPC, 8);
            Came::Ran
        }
        Create::Join if !room_join(h, g, joiner(w)) => Came::NoMemory,
        Create::Join => {
            join(h, g, k, joiner(w));
            Came::Ran
        }
    }
}

/// What `c` made, given back, so the next try starts from the same world.
fn undo(h: &mut Held, w: u32, c: Create) {
    match c {
        Create::Open => close(h, other(w), key(w) + 1),
        Create::Join => assert!(!leave(h, p(w), key(w), joiner(w))),
        _ => run(h, p(w), key(w), Call::Delete { slot: MADE }).unwrap(),
    }
}

/// How a try starts. `Tight`: every table cut to its length, so each one
/// the call grows must allocate. `Spare`: the room the call takes already
/// taken, with memory to spare, so what it must still allocate is only
/// what it needs for a moment: the scratch table of a make that sweeps,
/// the table of an open.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Start {
    Tight,
    Spare,
}

fn start(h: &mut Held, w: u32, c: Create, s: Start) {
    if s == Start::Tight {
        tight(h);
        return;
    }
    let ok = match c {
        Create::Endpoint | Create::Notification => room(h, p(w)),
        Create::Open => room_open(h, other(w), 8),
        Create::Join => room_join(h, p(w), joiner(w)),
        Create::Copy | Create::Mint => true,
    };
    assert!(ok, "worker {w}: no room for {c:?} with no limit on the heap");
}

/// One try of `c` by worker `w` with `left` bytes free, started as `s`:
/// refused for want of memory, it left the world as it was; run, what it
/// made is given back.
fn probe(h: &mut Held, w: u32, c: Create, s: Start, left: usize) -> Came {
    start(h, w, c, s);
    let was = state(h);
    let got = with_heap_left(left, || create(h, w, c));
    match got {
        Came::NoMemory => assert_eq!(
            state(h),
            was,
            "worker {w}: {c:?} with {left} bytes left half made something"
        ),
        Came::Ran => undo(h, w, c),
    }
    got
}

/// Worker `w`'s tries; how many of each create were refused for want of
/// memory. Each try finds, to eight bytes, the least memory the call runs
/// with: the bytes free doubled until it runs, then halved between. A
/// room that missed what the call takes says yes a few bytes too soon,
/// and the call's own allocation then fails at that edge.
fn attempts(world: &Mutex<Held>, w: u32, tries: usize) -> [usize; 6] {
    let mut refused = [0; 6];
    for n in 0..tries {
        let i = (n + w as usize) % CREATES.len();
        let c = CREATES[i];
        let s = if n / CREATES.len() % 2 == 0 { Start::Tight } else { Start::Spare };
        let mut h = world.lock().unwrap();
        let (mut lo, mut hi) = (None, 0);
        while probe(&mut h, w, c, s, hi) == Came::NoMemory {
            refused[i] += 1;
            lo = Some(hi);
            hi = (hi * 2).max(8);
            assert!(hi <= 1 << 24, "worker {w} try {n}: {c:?} did not run with 16 MiB free");
        }
        if let Some(mut lo) = lo {
            while hi - lo > 8 {
                let mid = (lo + hi) / 2 / 8 * 8;
                if probe(&mut h, w, c, s, mid) == Came::Ran {
                    hi = mid;
                } else {
                    refused[i] += 1;
                    lo = mid;
                }
            }
        }
        if n % 50 == 0 {
            let bad = super::invariants::broken(&h);
            assert!(bad.is_empty(), "worker {w} try {n}: {bad:?}");
        }
    }
    refused
}

/// The counts a run must give back.
fn counts(h: &Held) -> (usize, usize, usize) {
    let handles = h.tables.iter().map(|t| t.slots.iter().filter(|s| s.is_some()).count()).sum();
    let live = h.owners.iter().filter(|&&o| o != 0).count();
    (handles, live, h.members.iter().map(Vec::len).sum())
}

/// `workers` threads making `tries` tries each on a world of their own:
/// the calls refused for want of memory, and the bytes not given back
/// once the world is freed, summed over every thread.
fn on_threads(workers: u32, tries: usize) -> ([usize; 6], i64) {
    let start = live_bytes();
    let world = Arc::new(Mutex::new(world(workers)));
    let before = counts(&world.lock().unwrap());
    let threads: Vec<_> = (0..workers)
        .map(|w| {
            let world = world.clone();
            thread::spawn(move || {
                let bytes = live_bytes();
                let refused = attempts(&world, w, tries);
                (refused, live_bytes() - bytes)
            })
        })
        .collect();
    let (mut refused, mut moved) = ([0; 6], 0);
    for t in threads {
        let (r, b) = t.join().unwrap();
        refused.iter_mut().zip(r).for_each(|(a, r)| *a += r);
        moved += b;
    }
    assert_eq!(counts(&world.lock().unwrap()), before, "the creates kept something");
    drop(Arc::try_unwrap(world).ok().expect("a worker kept the world"));
    (refused, live_bytes() - start + moved)
}

/// One run on the number of threads the parent names: run by the test below.
#[test]
fn create_calls_with_the_heap_nearly_full_on_threads() {
    let Ok(n) = std::env::var(ENV) else { return };
    let workers: u32 = n.parse().unwrap();
    // A run with no tries: what starting and ending the threads alone
    // moves between their counts.
    let (_, threads) = on_threads(workers, 0);
    let (refused, kept) = on_threads(workers, TRIES);
    assert_eq!(kept, threads, "{workers} threads: {} bytes were not given back", kept - threads);
    // A copy or mint takes a slot the table has: never memory.
    assert_eq!(
        (refused[2], refused[3]),
        (0, 0),
        "{workers} threads: a copy or mint was refused for memory"
    );
    for (c, r) in CREATES.iter().zip(refused) {
        println!("PRESSURE {workers} {c:?}: {r} refused for memory");
    }
}

#[test]
fn create_calls_with_the_heap_nearly_full_refuse_plainly_on_one_thread_and_eight() {
    let me = std::env::current_exe().unwrap();
    let path = module_path!().split_once("::").unwrap().1;
    let test = format!("{path}::create_calls_with_the_heap_nearly_full_on_threads");
    for workers in [1, 8] {
        let out = Command::new(&me)
            .args([test.as_str(), "--exact", "--nocapture", "--test-threads=1"])
            .env(ENV, workers.to_string())
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned()
            + &String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "on {workers} threads the run ended:\n{text}");
        for c in [Create::Endpoint, Create::Notification, Create::Open, Create::Join] {
            let at = format!("PRESSURE {workers} {c:?}: ");
            let line = text.lines().find_map(|l| l.split_once(at.as_str()).map(|(_, r)| r));
            let line = line.unwrap_or_else(|| panic!("on {workers} threads nothing ran:\n{text}"));
            let refused: usize = line.split(' ').next().unwrap().parse().unwrap();
            assert!(
                refused > 0,
                "on {workers} threads no {c:?} was refused: the heap was not nearly full"
            );
        }
    }
}
