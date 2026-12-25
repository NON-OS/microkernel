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

//! A thousand short programs, one after another, as the kernel starts and
//! ends them (capabilities::held: room_open, then open with OPEN_SLOTS; a
//! second thread with room_join, then join; at exit each thread leaves,
//! its leader last, and notice::released). Each program makes an endpoint
//! and a notification, calls itself through a Send copy and answers,
//! waits on its notification and signals it, and deletes the copy.
//!
//! Each program gives back every byte of the heap before the next starts,
//! and every count of the core is as it was: no handle, object, count,
//! waiter, queued thread, owed reply, kept message, member or link is kept.

use super::core_rule::ipc::{Msg, RIGHT_SEND};
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::{join, leave};
use super::core_rule::notice::{released, signal, wait};
use super::core_rule::objects::OBJECTS;
use super::core_rule::rendezvous::{poll, receive, reply, send, Now, Polled};
use super::core_rule::room::{room_join, room_open};
use super::core_rule::sweep::sweep;
use super::core_rule::{Call, Pid, KIND_ENDPOINT, KIND_NOTIFICATION};
use crate::proofs::proofs_4::ipc_wipe::watch::live_bytes;

const PROGRAMS: usize = 1_000;
const IPC: u64 = 1 << CLASS_IPC;
/// The slots a table is opened with (capabilities::held).
const OPEN_SLOTS: usize = 64;
const HELD: &str = include_str!("../../../../src/capabilities/held.rs");

/// One short program at leader `p` with a second thread `t`, process key
/// `k`, from its start to its end.
fn program(h: &mut Held, p: Pid, t: Pid, k: usize) {
    assert!(room_open(h, p, OPEN_SLOTS), "no room to open {p}");
    open(h, p, k, IPC, OPEN_SLOTS);
    assert!(room_join(h, p, t), "no room to join {t}");
    join(h, p, k, t);
    make(h, p, k, KIND_ENDPOINT, 1).unwrap();
    make(h, p, k, KIND_NOTIFICATION, 2).unwrap();
    run(h, p, k, Call::Copy { src: 1, dst: 3, rights: RIGHT_SEND }).unwrap();
    // The leader receives; the thread calls through the copy; it is answered.
    assert_eq!(receive(h, p, k, p, 1, 0).unwrap().now, Now::Wait);
    assert!(matches!(send(h, p, k, t, 3, Msg::EMPTY, true, 0).unwrap().now, Now::Wait));
    assert!(matches!(poll(h, p, k, p), Polled::Done(Some(_))), "{p}: no call taken");
    reply(h, p, k, p, Msg::EMPTY).unwrap();
    assert!(matches!(poll(h, p, k, t), Polled::Done(Some(_))), "{p}: no answer");
    // The thread waits on the notification; the leader signals it.
    assert_eq!(wait(h, p, k, t, 2, true).unwrap(), 0);
    signal(h, p, k, p, 2, 1).unwrap();
    assert_eq!(wait(h, p, k, t, 2, true).unwrap(), 1);
    h.waits.unlist(t);
    run(h, p, k, Call::Delete { slot: 3 }).unwrap();
    // It exits: its thread leaves, then its leader, which closes its table.
    assert!(!leave(h, p, k, t), "{p}: closed before its leader left");
    assert!(leave(h, p, k, p), "{p}: its table did not close");
    drop(released(h));
}

#[derive(Debug, PartialEq)]
struct Count {
    handles: usize,
    objects: usize,
    charged: u64,
    inside: usize,
    listed: usize,
    via: usize,
    queued: usize,
    owed: usize,
    kept: usize,
    members: usize,
    links: usize,
    open: usize,
}

/// What the core holds, past a sweep such as the next make would run.
fn count(h: &mut Held) -> Count {
    sweep(&mut h.objects, &h.tables, &mut h.ipc, &mut h.notes, &h.waits.note, &mut h.quota);
    Count {
        handles: h.tables.iter().map(|t| t.slots.iter().filter(|s| s.is_some()).count()).sum(),
        objects: h.objects.used.iter().filter(|&&u| u).count(),
        charged: h.quota.count.iter().map(|&c| u64::from(c)).sum(),
        inside: h.waits.actor.iter().filter(|a| a.is_some()).count(),
        listed: h.waits.note.iter().map(Vec::len).sum(),
        via: h.waits.via.iter().filter(|v| v.is_some()).count(),
        queued: h.ipc.queues.iter().filter(|q| q.head.is_some()).count(),
        owed: h.ipc.reply_to.iter().filter(|r| r.is_some()).count(),
        kept: h.ipc.inbox.iter().filter(|m| m.is_some()).count(),
        members: h.members.iter().map(Vec::len).sum(),
        links: h
            .tables
            .iter()
            .map(|t| t.links.iter().filter(|l| **l != Default::default()).count())
            .sum(),
        open: h.tables.iter().filter(|t| t.slots.capacity() > 0).count(),
    }
}

/// A world past the growth of its object tables: programs at `p` until
/// the pool has handed out every index, so nothing kept by index grows.
fn grown(p: Pid) -> Held {
    let mut h = Held::new(0, 0);
    let mut n = 0;
    while h.objects.used.len() < OBJECTS {
        program(&mut h, p, p + 1, 0x1_0000 + n);
        n += 1;
    }
    for _ in 0..100 {
        program(&mut h, p, p + 1, 0x1_0000 + n);
        n += 1;
    }
    h
}

#[test]
fn the_model_opens_as_the_kernel_does() {
    for line in [
        "pub const OPEN_SLOTS: usize = 64;",
        "if !super::core::room::room_open(held, pid, OPEN_SLOTS) {",
        "open(held, pid, key, classes, OPEN_SLOTS);",
        "if !super::core::room::room_join(held, group, tid) {",
        "join(held, group, key, tid);",
        "leave(h, group, key, pid);",
        "stir(h)",
    ] {
        assert!(HELD.contains(line), "held.rs no longer has: {line}");
    }
}

#[test]
fn a_thousand_programs_give_back_every_byte_each_time() {
    let mut h = grown(10);
    let start = count(&mut h);
    for n in 0..PROGRAMS {
        let before = live_bytes();
        program(&mut h, 10, 11, 0x9_0000 + n);
        assert_eq!(live_bytes(), before, "program {n} kept bytes");
    }
    assert_eq!(count(&mut h), start);
}
