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

//! Room before a make (core::room): once room says yes, core::make grows
//! nothing, so no allocation it makes can fail. Each table a new object
//! reaches keeps the capacity room gave it, whether the make takes a fresh
//! index, reuses a swept one, is refused for its quota, or runs the pool
//! out; and room asks for no more than one index more each time. Opening
//! a table, a thread joining one and a thread listed on a notification
//! grow nothing after their room is taken either.

use super::core_rule::life::{close, open, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::join;
use super::core_rule::notice::wait;
use super::core_rule::room::{room, room_join, room_open, room_wait};
use super::core_rule::KIND_NOTIFICATION;

const IPC: u64 = 1 << CLASS_IPC;
const KEY: usize = 0xE000;

/// The capacity of every table a make can grow.
fn capacities(h: &Held) -> [usize; 8] {
    [
        h.objects.gen.capacity(),
        h.objects.kind.capacity(),
        h.objects.used.capacity(),
        h.objects.free.capacity(),
        h.ipc.queues.capacity(),
        h.notes.word.capacity(),
        h.quota.maker.capacity(),
        h.quota.count.capacity(),
    ]
}

/// A make by `pid` after room: true when it made, and nothing grew.
fn made_in_room(h: &mut Held, pid: u32, slot: u32) -> bool {
    assert!(room(h, pid), "room was refused with memory to spare");
    let before = capacities(h);
    let made = make(h, pid, KEY + pid as usize, KIND_NOTIFICATION, slot).is_ok();
    assert_eq!(capacities(h), before, "the make grew a table room had not made room in");
    made
}

#[test]
fn a_make_after_room_grows_nothing_made_refused_or_swept() {
    let mut h = Held::new(0, 0);
    for p in 1..=3u32 {
        open(&mut h, p, KEY + p as usize, IPC, 128);
    }
    for s in 1..=64 {
        assert!(made_in_room(&mut h, 1, s), "slot {s}");
    }
    assert!(!made_in_room(&mut h, 1, 65), "its quota is spent: refused, after a sweep");
    for s in 1..=10 {
        assert!(made_in_room(&mut h, 2, s));
    }
    close(&mut h, 1, KEY + 1);
    for s in 1..=64 {
        assert!(made_in_room(&mut h, 3, s), "reusing what process 1 left: slot {s}");
    }
}

#[test]
fn room_asks_for_one_index_more_at_most() {
    let mut h = Held::new(0, 0);
    open(&mut h, 1, KEY + 1, IPC, 8);
    assert!(room(&mut h, 1));
    let used = h.objects.used.len();
    assert!(h.objects.gen.len() == used && h.objects.gen.capacity() >= used + 1);
    assert!(
        capacities(&h).iter().all(|&c| c <= 64),
        "room made a table far larger than one more: {:?}",
        capacities(&h)
    );
}

/// The capacity of every table kept by pid, then of each member and waiter
/// list there is.
fn per_pid(h: &Held) -> Vec<usize> {
    let mut c = vec![
        h.tables.capacity(),
        h.owners.capacity(),
        h.members.capacity(),
        h.ipc.th.capacity(),
        h.ipc.space.capacity(),
        h.ipc.next.capacity(),
        h.ipc.inbox.capacity(),
        h.ipc.reply_to.capacity(),
        h.waits.actor.capacity(),
        h.waits.taken.capacity(),
        h.waits.landed.capacity(),
        h.waits.via.capacity(),
        h.quota.count.capacity(),
        h.waits.note.capacity(),
    ];
    c.extend(h.members.iter().map(Vec::capacity));
    c.extend(h.waits.note.iter().map(Vec::capacity));
    c
}

/// The tables kept by pid kept their capacity from `before` to `after`. The
/// new table and its member list are allocated by open itself, after room
/// has allocated and freed the same sizes.
fn grew_nothing(before: &[usize], after: &[usize]) -> bool {
    before[..14] == after[..14]
}

#[test]
fn opening_joining_and_listing_after_room_grow_nothing() {
    let mut h = Held::new(0, 0);
    for p in [1u32, 2, 9, 40, 41] {
        assert!(room_open(&mut h, p, 8));
        let before = per_pid(&h);
        open(&mut h, p, KEY + p as usize, IPC, 8);
        assert!(
            grew_nothing(&before, &per_pid(&h)),
            "opening pid {p} grew a table room had not made room in"
        );
    }
    make(&mut h, 1, KEY + 1, KIND_NOTIFICATION, 1).unwrap();
    for tid in [100u32, 101, 300] {
        assert!(room_join(&mut h, 1, tid));
        let before = per_pid(&h);
        join(&mut h, 1, KEY + 1, tid);
        assert_eq!(per_pid(&h), before, "thread {tid} joining grew a table");
        assert!(room_wait(&mut h, 1, tid, 1));
        let before = per_pid(&h);
        assert_eq!(wait(&mut h, 1, KEY + 1, tid, 1, true), Ok(0));
        assert_eq!(per_pid(&h), before, "listing thread {tid} grew a table");
    }
    let bad = super::invariants::broken(&h);
    assert!(bad.is_empty(), "{bad:?}");
}
