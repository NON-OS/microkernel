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

//! What the capability core costs with 200 processes, as one core with
//! 256 MB runs them: each a table of the 64 slots a process opens with
//! (capabilities::held OPEN_SLOTS) and one thread beside its leader, a
//! server whose endpoint every other process holds a copy of, and in each
//! process an endpoint, a notification and a chain of copies of them.
//! Measured: looking a capability up, a send and the receive that takes
//! it, and a process ending (its last thread leaving, its table closing),
//! in instructions-proportional time on the host and in bytes held.
//! NONOS_CAP_COST=print prints them.

use std::time::Instant;

use super::core_rule::ipc::{Msg, MSG_WORDS, RIGHT_SEND};
use super::core_rule::life::{open, Held};
use super::core_rule::look::identify;
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::{join, leave};
use super::core_rule::notice::released;
use super::core_rule::rendezvous::{receive, send};
use super::core_rule::{Call, Pid, SlotRef, KIND_ENDPOINT, KIND_NOTIFICATION};
use super::invariants::broken;

pub const PROCS: Pid = 200;
const SLOTS: usize = 64;
const SERVER: Pid = 1;
/// Slot 1: the server's endpoint, or a client's copy of it. 2 and 3: the
/// process's own endpoint and notification. 4 on: copies of them.
const EP: u32 = 1;
const COPIES: u32 = 40;

pub fn key(p: Pid) -> usize {
    0x1000 + p as usize
}

pub fn thread(p: Pid) -> Pid {
    1000 + p
}

fn msg(id: u64) -> Msg {
    let mut words = [0; MSG_WORDS];
    words[0] = id;
    Msg { words, len: 8 }
}

/// Open `p` with its thread, its own objects and its copies.
fn populate(h: &mut Held, p: Pid) {
    open(h, p, key(p), 1 << CLASS_IPC, SLOTS);
    join(h, p, key(p), thread(p));
    make(h, p, key(p), KIND_ENDPOINT, 2).unwrap();
    make(h, p, key(p), KIND_NOTIFICATION, 3).unwrap();
    for c in 0..COPIES {
        let src = if c < 2 { 2 + c } else { 4 + c - 2 };
        let rights = h.tables[p as usize].slots[src as usize].unwrap().rights;
        let call = Call::Copy { src, dst: 4 + c, rights };
        super::core_rule::life::run(h, p, key(p), call).unwrap();
    }
}

/// The server's endpoint handed to `p` at its slot 1, derived from it.
fn hand_server(h: &mut Held, p: Pid) {
    let mut ep = h.tables[SERVER as usize].slots[EP as usize].unwrap();
    ep.rights = RIGHT_SEND;
    ep.parent = Some(SlotRef { pid: SERVER, handle: EP });
    h.tables[p as usize].slots[EP as usize] = Some(ep);
}

pub fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, SERVER, key(SERVER), 1 << CLASS_IPC, SLOTS);
    join(&mut h, SERVER, key(SERVER), thread(SERVER));
    make(&mut h, SERVER, key(SERVER), KIND_ENDPOINT, EP).unwrap();
    for p in 2..=PROCS {
        populate(&mut h, p);
        hand_server(&mut h, p);
    }
    super::core_rule::links::rebuild(&mut h.tables);
    h
}

/// Bytes the core's tables hold: slots, links, members and per-pid state.
pub fn held_bytes(h: &Held) -> usize {
    use core::mem::size_of_val;
    let tables: usize = h
        .tables
        .iter()
        .map(|t| {
            t.slots.capacity() * 40
                + t.links.capacity() * size_of_val(&super::core_rule::links::Link::NONE)
        })
        .sum();
    let members: usize = h.members.iter().map(|m| m.capacity() * 4).sum();
    tables + members + h.ipc.th.capacity() * 64 + h.objects.gen.capacity() * 8
}

/// Nanoseconds per run of `f`, the best of five batches of `n`.
fn per(n: u32, mut f: impl FnMut(u32)) -> f64 {
    (0..5)
        .map(|_| {
            let t = Instant::now();
            (0..n).for_each(&mut f);
            t.elapsed().as_nanos() as f64 / f64::from(n)
        })
        .fold(f64::MAX, f64::min)
}

#[derive(Debug)]
pub struct Cost {
    pub lookup_ns: f64,
    pub send_receive_ns: f64,
    pub exit_ns: f64,
    pub server_exit_ns: f64,
    pub bytes: usize,
}

pub fn measure() -> Cost {
    let mut h = world();
    let bytes = held_bytes(&h);
    let lookup_ns = per(20_000, |i| {
        let p = 2 + i % (PROCS - 1);
        let _ = identify(&h, p, key(p), 4 + i % COPIES);
    });
    // A client sends, blocking; the server's thread receives it.
    let send_receive_ns = per(2_000, |i| {
        let p = 2 + i % (PROCS - 1);
        let _ = send(&mut h, p, key(p), thread(p), EP, msg(u64::from(i)), false, 0);
        let _ = receive(&mut h, SERVER, key(SERVER), thread(SERVER), EP, 0);
    });
    // A client ends: its thread, then its leader; then it comes back for
    // the next round, which is not counted.
    let mut exit = Vec::new();
    for round in 0..5 {
        let t = Instant::now();
        for p in 2..=PROCS {
            leave(&mut h, p, key(p), thread(p));
            leave(&mut h, p, key(p), p);
            let _ = released(&mut h);
        }
        exit.push(t.elapsed().as_nanos() as f64 / f64::from(PROCS - 1));
        assert!(broken(&h).is_empty(), "round {round}: {:?}", broken(&h));
        for p in 2..=PROCS {
            populate(&mut h, p);
            hand_server(&mut h, p);
        }
        super::core_rule::links::rebuild(&mut h.tables);
    }
    let exit_ns = exit.into_iter().fold(f64::MAX, f64::min);
    // The server ends while 199 copies of its endpoint are out.
    let t = Instant::now();
    leave(&mut h, SERVER, key(SERVER), thread(SERVER));
    leave(&mut h, SERVER, key(SERVER), SERVER);
    let _ = released(&mut h);
    let server_exit_ns = t.elapsed().as_nanos() as f64;
    assert!(broken(&h).is_empty());
    Cost { lookup_ns, send_receive_ns, exit_ns, server_exit_ns, bytes }
}

#[test]
fn two_hundred_processes_cost_what_they_are_measured_at() {
    let cost = measure();
    if std::env::var("NONOS_CAP_COST").as_deref() == Ok("print") {
        println!("{cost:#?}");
    }
    assert!(cost.bytes < 4 << 20, "{} bytes for 200 tables", cost.bytes);
}
