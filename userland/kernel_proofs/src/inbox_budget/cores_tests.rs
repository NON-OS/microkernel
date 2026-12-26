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

//! The IPC byte budget as one core and eight see it (budget/held.rs,
//! held_release.rs, own.rs), with the kernel's locks: each inbox its own
//! books under its own lock, then the total and the group allowances under
//! one, as inbox/traffic.rs takes them. Sender groups on 1 and on 8 threads
//! send messages of every size into eight inboxes, two of which each of
//! four groups owns, and take messages out at random. At every admission no inbox holds
//! past its cap, no sender past its share of an inbox, no group past its
//! own allowance, and every inbox together past the heap cap; once every
//! message is taken out, every count is back at zero.

use super::budget::{cost, total_cap, Held, Own, INBOX_BYTES_MAX, OWN_BYTES_MAX, SHARE_BYTES_MAX};
use std::collections::VecDeque;
use std::sync::{Barrier, Mutex};

const INBOXES: u32 = 8;
const SLOTS: usize = 1024;
const MAX_MESSAGE: usize = 1 << 20;
/// A 256 MiB kernel heap: the total held to half of it.
const HEAP: usize = 256 << 20;

/// A message waiting: its sender, whether it is of the group, its cost.
type Waiting = (u32, bool, usize);

/// One inbox: its books and its queue, and the
/// group of the threads that own it.
struct Inbox {
    owner: u32,
    q: Mutex<(Held, VecDeque<Waiting>)>,
}

struct Books {
    total: usize,
    groups: Own,
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// `groups` sender groups, one thread each, `rounds` sends or takes each;
/// how many sends were admitted.
fn run(groups: u32, rounds: usize, seed: u64) -> usize {
    let inboxes: Vec<Inbox> = (0..INBOXES)
        .map(|i| Inbox { owner: 1 + i, q: Mutex::new((Held::new(SLOTS), VecDeque::new())) })
        .collect();
    let books = Mutex::new(Books { total: 0, groups: Own::new() });
    let cap = total_cap(HEAP);
    let gate = Barrier::new(groups as usize);
    let (inboxes, books, gate) = (&inboxes, &books, &gate);
    let admitted: usize = std::thread::scope(|s| {
        let all: Vec<_> = (0..groups)
            .map(|g| {
                s.spawn(move || {
                    let group = 1 + g;
                    let mut rng = Rng(seed ^ (u64::from(group) << 32) | 1);
                    let mut took = 0;
                    gate.wait();
                    for _ in 0..rounds {
                        let inbox = &inboxes[rng.below(u64::from(INBOXES)) as usize];
                        let mut q = inbox.q.lock().unwrap();
                        if rng.below(3) == 0 {
                            if let Some((from, own, c)) = q.1.pop_front() {
                                let mut b = books.lock().unwrap();
                                let Books { total, groups } = &mut *b;
                                q.0.release_with(total, groups, from, own, c);
                            }
                            continue;
                        }
                        let size = match rng.below(4) {
                            0 => MAX_MESSAGE,
                            1 => rng.below(MAX_MESSAGE as u64) as usize,
                            _ => rng.below(512) as usize,
                        };
                        let c = cost(size + 32);
                        let own = inbox.owner == group;
                        let mut b = books.lock().unwrap();
                        let Books { total, groups } = &mut *b;
                        if q.0.admit_with(total, cap, groups, group, own, c) {
                            q.1.push_back((group, own, c));
                            took += 1;
                        }
                        assert!(*total <= cap, "every inbox together past the cap");
                        assert!(q.0.bytes() <= INBOX_BYTES_MAX, "an inbox past its cap");
                        assert!(q.0.held_by(group) <= SHARE_BYTES_MAX, "a sender past its share");
                        assert!(q.0.slots_of(group) <= SLOTS / 2, "a sender past its slots");
                        assert!(
                            groups.held_by(group) <= OWN_BYTES_MAX,
                            "a group past its own allowance"
                        );
                    }
                    took
                })
            })
            .collect();
        all.into_iter().map(|t| t.join().expect("a sender")).sum()
    });
    // What is left: every inbox's bytes add up to the total, and taking
    // every message out leaves nothing counted.
    let mut b = books.lock().unwrap();
    let Books { total, groups } = &mut *b;
    let held: usize = inboxes.iter().map(|i| i.q.lock().unwrap().0.bytes()).sum();
    assert_eq!(held, *total, "the total is the inboxes' bytes");
    for inbox in inboxes {
        let mut q = inbox.q.lock().unwrap();
        while let Some((from, own, c)) = q.1.pop_front() {
            q.0.release_with(total, groups, from, own, c);
        }
        assert_eq!(q.0.bytes(), 0);
        assert!((1..=groups_max()).all(|g| q.0.held_by(g) == 0 && q.0.slots_of(g) == 0));
    }
    assert_eq!(*total, 0, "every byte given back");
    assert!((1..=groups_max()).all(|g| groups.held_by(g) == 0), "every group allowance given back");
    admitted
}

fn groups_max() -> u32 {
    8
}

#[test]
fn the_budget_holds_on_one_core_and_on_eight() {
    for seed in 1..=12u64 {
        for groups in [1u32, 8] {
            let admitted = run(groups, 4000, seed * 0x9E37_79B9);
            assert!(admitted > 0, "{groups} groups, seed {seed}: nothing was ever admitted");
        }
    }
}

#[test]
fn one_group_alone_fills_no_inbox_past_half_however_hard_it_sends() {
    // One group, sending only: each inbox it does not own takes it to its
    // share, the one it owns to its own allowance, and no further.
    let inboxes: Vec<Mutex<Held>> = (0..INBOXES).map(|_| Mutex::new(Held::new(SLOTS))).collect();
    let mut books = Books { total: 0, groups: Own::new() };
    let c = cost(MAX_MESSAGE + 32);
    for (i, inbox) in inboxes.iter().enumerate() {
        let mut held = inbox.lock().unwrap();
        let own = i == 0;
        while held.admit_with(&mut books.total, total_cap(HEAP), &mut books.groups, 1, own, c) {}
        assert!(
            held.held_by(1) <= SHARE_BYTES_MAX
                && held.held_by(1) + c > SHARE_BYTES_MAX.min(OWN_BYTES_MAX)
        );
    }
}

#[test]
fn the_total_admits_to_its_cap_to_the_byte_and_not_one_past() {
    // A small heap, whose cap every inbox together reaches before their own.
    let heap = 48 << 20;
    let cap = total_cap(heap);
    let mut inboxes: Vec<Held> = (0..INBOXES).map(|_| Held::new(SLOTS)).collect();
    let (mut total, mut groups) = (0usize, Own::new());
    // The kernel's own messages (sender 0) are held to the inbox and the
    // total only: fill to one byte short of the cap.
    for held in inboxes.iter_mut() {
        while total < cap - 1 {
            let room = (INBOX_BYTES_MAX - held.bytes()).min(MAX_MESSAGE).min(cap - 1 - total);
            if room == 0 || !held.admit_with(&mut total, cap, &mut groups, 0, false, room) {
                break;
            }
        }
    }
    assert_eq!(total, cap - 1, "filled to one byte short");
    let last =
        inboxes.iter_mut().find(|h| h.bytes() + 2 <= INBOX_BYTES_MAX).expect("an inbox with room");
    assert!(!last.admit_with(&mut total, cap, &mut groups, 0, false, 2), "one byte past the cap");
    assert!(last.admit_with(&mut total, cap, &mut groups, 0, false, 1), "exactly the cap");
    assert_eq!(total, cap);
    assert!(!last.admit_with(&mut total, cap, &mut groups, 0, false, 1), "past a full total");
}
