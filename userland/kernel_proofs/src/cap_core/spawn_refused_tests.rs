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

//! Spawning with little memory, as the kernel spawns (capabilities::held:
//! open_process takes room_open then open with OPEN_SLOTS; join_thread
//! takes room_join then join; a make takes room then make; at exit each
//! thread leaves, its leader last, and notice::released), each program a
//! table, a second thread, an endpoint and a notification, until the heap
//! the core has left refuses one. On one core and on eight, each a thread
//! here taking the one lock the kernel's HELD is, the heap shared: each
//! step runs with what the heap has left, and adds what it took.
//!
//! Each refusal is the room refused, which open_process answers as ENOMEM
//! (SpawnError::NoMemory), and leaves the core as it was, its invariants
//! holding; a program it ran no step of holds nothing. With the heap
//! spent, a call that needs no memory still runs, and a program that
//! ends gives room for the next. Filled and emptied twice, the second
//! time holds no byte more than the first. NONOS_SPAWN_REFUSED=print
//! prints the figures.

use std::sync::atomic::{AtomicI64, AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Barrier, Mutex};
use std::time::Instant;

use super::core_rule::ipc::Msg;
use super::core_rule::life::{open, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::{join, leave};
use super::core_rule::notice::released;
use super::core_rule::rendezvous::{poll, receive, send, Polled};
use super::core_rule::room::{room, room_join, room_open};
use super::core_rule::sweep::sweep;
use super::core_rule::{Pid, KIND_ENDPOINT, KIND_NOTIFICATION};
use super::invariants::broken;
use crate::proofs::proofs_4::ipc_wipe::watch::{live_bytes, with_heap_left};

const IPC: u64 = 1 << CLASS_IPC;
/// The slots a table is opened with (capabilities::held).
const OPEN_SLOTS: usize = 64;
const HELD: &str = include_str!("../../../../src/capabilities/held.rs");
/// The heap left to the core: little, as when the rest of the kernel holds
/// the most of a 128 MB machine's 96 MB heap.
const BUDGET: i64 = 4 << 20;
/// Tasks the kernel runs at most (process::core::table::MAX_TASKS).
const MAX_TASKS: Pid = 4096;

fn key(p: Pid) -> usize {
    0x3000 + p as usize
}

/// The heap the core holds, shared by every thread here: what it has left
/// is the budget less this.
struct Heap {
    held: Mutex<Held>,
    used: AtomicI64,
    budget: i64,
    /// The next leader's pid, its thread the one after.
    next: AtomicU32,
}

impl Heap {
    fn new(budget: i64) -> Self {
        Heap {
            held: Mutex::new(Held::new(0, 0)),
            used: AtomicI64::new(0),
            budget,
            next: AtomicU32::new(2),
        }
    }

    /// `f` on the core under the lock, with what the heap has left; what it
    /// took counted for all.
    fn with<R>(&self, f: impl FnOnce(&mut Held) -> R) -> R {
        let mut h = self.held.lock().unwrap_or_else(|e| e.into_inner());
        let left = (self.budget - self.used.load(Relaxed)).max(0) as usize;
        let before = live_bytes();
        let r = with_heap_left(left, || f(&mut h));
        self.used.fetch_add(live_bytes() - before, Relaxed);
        r
    }
}

/// Why a spawn was refused: the step whose room was not there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Refused {
    Table,
    Thread,
    Object,
}

/// Leader `p` and thread `p + 1` spawned, with an endpoint at slot 2 and a
/// notification at slot 3; or refused at the first step with no room, and
/// the program ended, every step before it undone.
fn spawn(h: &mut Held, p: Pid) -> Result<(), Refused> {
    let (t, k) = (p + 1, key(p));
    if !room_open(h, p, OPEN_SLOTS) {
        return Err(Refused::Table);
    }
    open(h, p, k, IPC, OPEN_SLOTS);
    let undo = |h: &mut Held, joined: bool, why| {
        if joined {
            leave(h, p, k, t);
        }
        leave(h, p, k, p);
        drop(released(h));
        Err(why)
    };
    if !room_join(h, p, t) {
        return undo(h, false, Refused::Thread);
    }
    join(h, p, k, t);
    for (kind, slot) in [(KIND_ENDPOINT, 2), (KIND_NOTIFICATION, 3)] {
        if !room(h, p) {
            return undo(h, true, Refused::Object);
        }
        make(h, p, k, kind, slot).expect("a make with its room");
    }
    Ok(())
}

/// Program `p` ends: its thread, then its leader.
fn exit(h: &mut Held, p: Pid) {
    leave(h, p, key(p), p + 1);
    assert!(leave(h, p, key(p), p), "{p}: its table did not close");
    drop(released(h));
}

/// Open tables and thread members: what a refused spawn must leave as it was.
fn shape(h: &Held) -> (usize, usize, usize) {
    let open = h.tables.iter().filter(|t| t.slots.capacity() > 0).count();
    let members = h.members.iter().map(Vec::len).sum();
    let objects = h.objects.used.iter().filter(|&&u| u).count();
    (open, members, objects)
}

/// A call that needs no memory, with none left: `p` sends on its own
/// endpoint, its thread takes it.
fn usable(h: &mut Held, p: Pid) {
    with_heap_left(0, || {
        let (t, k) = (p + 1, key(p));
        let mut msg = Msg::EMPTY;
        msg.words[0] = u64::from(p);
        let _ = send(h, p, k, p, 2, msg, false, 0).expect("a send with no memory left");
        let _ = receive(h, p, k, t, 2, 0).expect("its receive");
        assert!(matches!(poll(h, p, k, p), Polled::Done(_)), "{p}: the send was taken");
    });
}

#[derive(Debug, Default)]
struct Fill {
    spawned: usize,
    refusals: Vec<Refused>,
    used: i64,
    spawn_ns: f64,
    refuse_ns: f64,
}

/// `workers` threads spawning on `heap` until each is refused. Each refusal
/// is checked to change nothing; then each worker's programs are still
/// usable, one ends and the next spawn has room.
fn fill(heap: &Arc<Heap>, workers: usize) -> (Fill, Vec<Vec<Pid>>) {
    let bar = Arc::new(Barrier::new(workers));
    let hs: Vec<_> = (0..workers)
        .map(|_| {
            let (heap, bar) = (heap.clone(), bar.clone());
            std::thread::spawn(move || {
                let mut mine = Vec::with_capacity(8192);
                let mut took = 0.0;
                bar.wait();
                let why = loop {
                    // Pids from one allocator, as the kernel's: the core's
                    // tables are kept by pid, so what they hold follows the
                    // highest pid handed out.
                    let p = heap.next.fetch_add(2, Relaxed);
                    let (got, ns, same) = heap.with(|h| {
                        let before = shape(h);
                        let t0 = Instant::now();
                        let got = spawn(h, p);
                        let ns = t0.elapsed().as_nanos() as f64;
                        let same = got.is_ok() || (shape(h) == before && broken(h).is_empty());
                        (got, ns, same)
                    });
                    assert!(same, "{p}: a refused spawn left the core changed");
                    match got {
                        Ok(()) => {
                            took += ns;
                            mine.push(p);
                        }
                        Err(why) => break (why, ns),
                    }
                };
                bar.wait();
                // The heap is spent for every worker now. One the others
                // outran to the lock may have spawned none: which spawn the
                // heap refuses is whose turn it was.
                if let Some(&last) = mine.last() {
                    heap.with(|h| usable(h, last));
                    heap.with(|h| exit(h, last));
                    let again = heap.with(|h| spawn(h, last));
                    assert_eq!(again, Ok(()), "{last}: the room an exit gave was not there");
                }
                (mine, why, took)
            })
        })
        .collect();
    let mut f = Fill::default();
    let mut all = Vec::new();
    let mut took = 0.0;
    let mut refused = 0.0;
    for h in hs {
        let (mine, (why, ns), t) = h.join().expect("a worker");
        f.spawned += mine.len();
        f.refusals.push(why);
        took += t;
        refused += ns;
        all.push(mine);
    }
    f.used = heap.used.load(Relaxed);
    f.spawn_ns = took / f.spawned.max(1) as f64;
    f.refuse_ns = refused / workers as f64;
    (f, all)
}

fn empty(heap: &Heap, all: &[Vec<Pid>]) {
    for p in all.iter().flatten() {
        heap.with(|h| exit(h, *p));
    }
    heap.with(|h| {
        // An object is freed at the next sweep, as the next make runs one.
        sweep(&mut h.objects, &h.tables, &mut h.ipc, &mut h.notes, &h.waits.note, &mut h.quota);
        assert!(broken(h).is_empty(), "{:?}", broken(h));
        assert_eq!(shape(h), (0, 0, 0), "every program gone");
    });
}

/// Filled and emptied twice on `workers` threads: the figures of the first,
/// and what the core held after each emptying.
fn twice(workers: usize) -> (Fill, i64, i64) {
    let heap = Arc::new(Heap::new(BUDGET));
    let (first, all) = fill(&heap, workers);
    empty(&heap, &all);
    heap.next.store(2, Relaxed);
    let after_one = heap.used.load(Relaxed);
    let (second, all) = fill(&heap, workers);
    empty(&heap, &all);
    let after_two = heap.used.load(Relaxed);
    assert!(
        second.spawned >= first.spawned * 99 / 100,
        "{workers} threads: {} spawned the second time, {} the first",
        second.spawned,
        first.spawned
    );
    (first, after_one, after_two)
}

fn print(label: &str, f: &Fill, one: i64, two: i64) {
    if std::env::var("NONOS_SPAWN_REFUSED").as_deref() == Ok("print") {
        std::println!(
            "{label}: {} programs in {} KiB, {} B each; spawn {:.0} ns, refusal {:.0} ns; \
             refused at {:?}; held after emptying {one} B, then {two} B",
            f.spawned,
            f.used >> 10,
            f.used / f.spawned as i64,
            f.spawn_ns,
            f.refuse_ns,
            f.refusals,
        );
    }
}

#[test]
fn spawning_until_refused_on_one_core_changes_nothing_and_leaks_nothing() {
    let (f, one, two) = twice(1);
    print("1 core", &f, one, two);
    assert!(f.spawned > 100, "{f:?}");
    assert!(f.used <= BUDGET, "{f:?}");
    assert!(two <= one, "emptied twice: {one} then {two} bytes held");
}

#[test]
fn spawning_until_refused_on_eight_cores_changes_nothing_and_leaks_nothing() {
    let (f, one, two) = twice(8);
    print("8 cores", &f, one, two);
    assert_eq!(f.refusals.len(), 8, "every worker refused");
    assert!(f.spawned > 100, "{f:?}");
    assert!(f.used <= BUDGET, "{f:?}");
    assert!(two <= one, "emptied twice: {one} then {two} bytes held");
}

/// What the core holds with as many programs as the kernel has tasks for
/// (MAX_TASKS, a leader and a thread each): an eighth of the heap of a 128
/// MB machine, so there the task ceiling refuses a spawn before the core's
/// room does, unless the rest of the kernel has the heap.
#[test]
fn the_most_tasks_the_kernel_runs_fit_the_core_in_little_memory() {
    let heap = Heap::new(i64::MAX);
    let all: Vec<Pid> = (0..MAX_TASKS / 2).map(|i| 2 + 2 * i).collect();
    for &p in &all {
        heap.with(|h| spawn(h, p)).expect("no budget to be refused by");
    }
    let held = heap.used.load(Relaxed);
    if std::env::var("NONOS_SPAWN_REFUSED").as_deref() == Ok("print") {
        std::println!("{} programs, {MAX_TASKS} tasks: {} KiB", all.len(), held >> 10);
    }
    // 12.8 MB measured: an eighth of the 96 MB heap of a 128 MB machine.
    assert!(held < 16 << 20, "{held} bytes for {MAX_TASKS} tasks");
    empty(&heap, &[all]);
}

/// The kernel refuses the spawn when the room is not there, and says so.
#[test]
fn the_kernel_refuses_a_spawn_without_room_as_this_one_is() {
    let open = HELD.split("pub fn open_process").nth(1).expect("open_process");
    let at = open.find("if !super::core::room::room_open(held, pid, OPEN_SLOTS) {").expect("room");
    let refused = open[at..].find("return false;").expect("refused");
    assert!(refused < open[at..].find("open(held, pid, key, classes, OPEN_SLOTS);").expect("open"));
    assert!(HELD.contains("pub const OPEN_SLOTS: usize = 64;"));
}

/// Each step of a spawn refused in turn: with every few bytes left from
/// none to what a whole spawn takes, a spawn either runs or is refused at
/// one step, and a refused one leaves the core as it was, its invariants
/// holding, and holds nothing once it is undone.
#[test]
fn a_spawn_refused_at_any_step_leaves_the_core_as_it_was() {
    let mut h = Held::new(0, 0);
    let base: Vec<Pid> = (0..16).map(|i| 2 + 2 * i).collect();
    for &p in &base {
        spawn(&mut h, p).expect("room enough");
    }
    let mut seen = Vec::new();
    let mut p = 2 + 2 * base.len() as Pid;
    for left in (0..16 << 10).step_by(16) {
        let before = (shape(&h), live_bytes());
        match with_heap_left(left, || spawn(&mut h, p)) {
            Ok(()) => {
                exit(&mut h, p);
                p += 2;
            }
            Err(why) => {
                assert_eq!(shape(&h), before.0, "{left} B left: refused at {why:?}, changed");
                assert!(broken(&h).is_empty(), "{left} B left: {:?}", broken(&h));
                if !seen.contains(&why) {
                    seen.push(why);
                }
            }
        }
        // What a refused spawn reserved stays for the next to use: one more
        // try with no room spared gains nothing past it.
        let kept = live_bytes() - before.1;
        let again = live_bytes();
        let _ = with_heap_left(0, || spawn(&mut h, p));
        assert!(live_bytes() <= again, "{left} B left: a second refusal took {kept} B more");
    }
    seen.sort_by_key(|w| *w as u8);
    assert_eq!(seen, [Refused::Table, Refused::Thread, Refused::Object], "every step refused");
    for &q in &base {
        exit(&mut h, q);
    }
}
