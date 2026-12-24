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

//! No handle, object or byte kept: every kind of thing the capability core
//! makes is made and given back 100,000 times (core::make, core::step,
//! core::rendezvous, core::notice, life::open and close, member::join and
//! leave). After each kind, past a first thousand that let the tables
//! grow, and a sweep such as the next make would run, the handles held in
//! every table, the objects in use, each process's count of objects and the
//! threads listed or queued are what they were before, and so are the heap
//! bytes held; a table made and closed each round may grow its objects to
//! the size of the pool, and no further. The state is whole every 10,000
//! rounds.

use super::core_rule::ipc::{Msg, RIGHT_GRANT, RIGHT_SEND};
use super::core_rule::life::{close, open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::{join, leave};
use super::core_rule::notice::{signal, wait};
use super::core_rule::rendezvous::{receive, send, Now};
use super::core_rule::sweep::sweep;
use super::core_rule::{Call, SlotRef, KIND_ENDPOINT, KIND_NOTIFICATION};
use crate::proofs::proofs_4::ipc_wipe::watch::live_bytes;

const ROUNDS: usize = 100_000;
const WARM: usize = 1_000;
/// Past every index of the pool: a kind that makes an object in a new
/// table each round (`table`) takes a fresh index each time, since the
/// reopened pid's count starts again and no sweep runs until the pool is
/// full; from there the sweep frees them and the heap stops growing.
const LATE: usize = 80_000;
const A: u32 = 1;
const B: u32 = 2;
/// The pid opened and closed again and again, and the thread that joins A.
const SPARE: u32 = 3;
const JOINER: u32 = 150;
/// A: its endpoint at 1 (B holds a copy, at 1, to receive through), its
/// notification at 2, the slot things are made in at 5. B lands in 5.
const EP: u32 = 1;
const NOTE: u32 = 2;
const WORK: u32 = 5;

fn key(p: u32) -> usize {
    0x9000 + p as usize
}

fn world() -> Held {
    let mut h = Held::new(0, 0);
    for p in [A, B] {
        open(&mut h, p, key(p), 1 << CLASS_IPC, 8);
        join(&mut h, p, key(p), 100 * p);
    }
    make(&mut h, A, key(A), KIND_ENDPOINT, EP).unwrap();
    make(&mut h, A, key(A), KIND_NOTIFICATION, NOTE).unwrap();
    let mut ep = h.tables[A as usize].slots[EP as usize].unwrap();
    ep.parent = Some(SlotRef { pid: A, handle: EP });
    h.tables[B as usize].slots[EP as usize] = Some(ep);
    super::core_rule::links::rebuild(&mut h.tables);
    h
}

/// What must come back: handles held, objects in use, each process's count
/// of objects, threads listed on notifications or queued on endpoints, live
/// tables and the threads of each.
#[derive(Debug, PartialEq)]
struct Count {
    handles: usize,
    objects: usize,
    charged: Vec<u32>,
    listed: usize,
    queued: usize,
    tables: usize,
    members: usize,
}

fn count(h: &mut Held) -> Count {
    sweep(&mut h.objects, &h.tables, &mut h.ipc, &mut h.notes, &h.waits.note, &mut h.quota);
    Count {
        handles: h.tables.iter().map(|t| t.slots.iter().filter(|s| s.is_some()).count()).sum(),
        objects: h.objects.used.iter().filter(|&&u| u).count(),
        charged: (0..=SPARE).map(|p| h.quota.of(p)).collect(),
        listed: h.waits.note.iter().map(Vec::len).sum(),
        queued: h.ipc.queues.iter().filter(|q| q.head.is_some()).count(),
        tables: h.tables.iter().filter(|t| t.live).count(),
        members: h.members.iter().map(Vec::len).sum(),
    }
}

/// One round of `kind`: something made, then given back.
fn round(h: &mut Held, kind: &str, n: usize) {
    let ka = key(A);
    match kind {
        "endpoint" | "notification" => {
            let k = if kind == "endpoint" { KIND_ENDPOINT } else { KIND_NOTIFICATION };
            make(h, A, ka, k, WORK).unwrap();
            run(h, A, ka, Call::Delete { slot: WORK }).unwrap();
        }
        "copy" => {
            run(h, A, ka, Call::Copy { src: EP, dst: WORK, rights: RIGHT_SEND }).unwrap();
            run(h, A, ka, Call::Delete { slot: WORK }).unwrap();
        }
        "mint" => {
            let badge = 1 + n as u64;
            run(h, A, ka, Call::Mint { src: NOTE, dst: WORK, rights: 1, badge }).unwrap();
            run(h, A, ka, Call::Delete { slot: WORK }).unwrap();
        }
        "carried" => {
            let w = receive(h, B, key(B), 200, EP, WORK).unwrap();
            assert_eq!(w.now, Now::Wait);
            send(h, A, ka, 100, EP, Msg::EMPTY, false, NOTE).unwrap();
            let got = super::core_rule::rendezvous::poll(h, B, key(B), 200);
            assert!(matches!(got, super::core_rule::rendezvous::Polled::Done(Some(_))), "{got:?}");
            run(h, B, key(B), Call::Delete { slot: WORK }).unwrap();
        }
        "table" => {
            open(h, SPARE, 0x5000 + n, 1 << CLASS_IPC, 8);
            make(h, SPARE, 0x5000 + n, KIND_NOTIFICATION, 1).unwrap();
            close(h, SPARE, 0x5000 + n);
        }
        "thread" => {
            join(h, A, ka, JOINER);
            assert!(!leave(h, A, ka, JOINER), "A closed with its leader in it");
        }
        "listed" => {
            assert_eq!(wait(h, A, ka, 100, NOTE, true).unwrap(), 0);
            let woken = signal(h, A, ka, 100, NOTE, 1).unwrap();
            assert_eq!(woken, vec![100]);
            assert_eq!(wait(h, A, ka, 100, NOTE, false).unwrap(), 1);
        }
        _ => unreachable!(),
    }
}

#[test]
fn making_and_giving_back_each_kind_keeps_no_handle_object_or_byte() {
    let mut h = world();
    // The rights A's endpoint copy carries: send and grant are enough here.
    assert_eq!(
        h.tables[A as usize].slots[EP as usize].unwrap().rights & (RIGHT_SEND | RIGHT_GRANT),
        RIGHT_SEND | RIGHT_GRANT
    );
    for kind in ["endpoint", "notification", "copy", "mint", "carried", "table", "thread", "listed"]
    {
        // Warm rounds let every table grow to what the kind needs: the pool
        // takes fresh indices until the quota is spent, then sweeps and
        // reuses them.
        for n in 0..WARM {
            round(&mut h, kind, ROUNDS + 1 + n);
        }
        let (before, bytes) = (count(&mut h), live_bytes());
        let mut late = 0;
        for n in 1..=ROUNDS {
            round(&mut h, kind, n);
            if n % 10_000 == 0 {
                let bad = super::invariants::broken(&h);
                assert!(bad.is_empty(), "{kind} round {n}: {bad:?}");
            }
            if n == LATE {
                late = live_bytes();
            }
        }
        assert_eq!(count(&mut h), before, "{kind}: {ROUNDS} rounds kept something");
        assert_eq!(live_bytes(), late, "{kind}: the heap still grew past round {LATE}");
        if kind != "table" {
            assert_eq!(live_bytes(), bytes, "{kind}: {ROUNDS} rounds kept heap bytes");
        }
    }
}
