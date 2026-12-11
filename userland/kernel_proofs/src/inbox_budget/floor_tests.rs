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

//! The inbox total against the free bytes of the heap (NKA-2026-137): the
//! the case of audit, a capsule with IPC sending 1 MiB messages to many inboxes
//! while the rest of the kernel already holds most of the heap. The fixed
//! cap let IPC take the heap to its floor; now IPC stops where the heap
//! keeps its floor, whatever the rest holds.

use super::budget::{cap_now, cost, total_cap, Held, Own};

const MIB: usize = 1 << 20;
const FLOOR: usize = 16 * MIB;
const HEAP: usize = 96 * MIB;
const SLOTS: usize = 1024;

fn big() -> usize {
    cost(MIB + 32)
}

/// Send `big()` messages from sender after sender into fresh inboxes, with
/// the free bytes of the heap falling by the cost of each message, until refused.
fn flood(free_at_start: usize) -> (usize, usize) {
    let (mut total, mut free, mut groups) = (0usize, free_at_start, Own::new());
    for sender in 1..=256u32 {
        let mut held = Held::new(SLOTS);
        loop {
            let cap = cap_now(HEAP, free, FLOOR, total);
            if !held.admit_with(&mut total, cap, &mut groups, sender, false, big()) {
                break;
            }
            free -= big();
        }
    }
    (total, free)
}

#[test]
fn the_audits_flood_stops_at_the_floor_whatever_the_rest_holds() {
    for used_mib in 0..=96 {
        let free_at_start = HEAP - used_mib * MIB;
        let (total, free) = flood(free_at_start);
        assert!(total <= total_cap(HEAP), "{used_mib} MiB used: {total} queued");
        if free_at_start >= FLOOR {
            assert!(free >= FLOOR, "{used_mib} MiB used: {free} free");
        } else {
            assert_eq!(total, 0, "{used_mib} MiB used: a heap under its floor takes nothing");
        }
    }
}

#[test]
fn a_roomy_heap_still_takes_the_whole_cap() {
    assert_eq!(cap_now(HEAP, HEAP, FLOOR, 0), total_cap(HEAP));
    assert_eq!(cap_now(HEAP, 0, FLOOR, 5), 5, "nothing more, nothing taken back");
    assert_eq!(cap_now(usize::MAX, usize::MAX, 0, usize::MAX), total_cap(usize::MAX));
}

#[test]
fn the_kernel_asks_the_heap_at_every_admission() {
    let traffic = include_str!("../../../../src/ipc/nonos_inbox/inbox/traffic.rs");
    let books = include_str!("../../../../src/ipc/nonos_inbox/inbox/books.rs");
    let at = traffic.find("let cap = cap_now(*bytes);").expect("the cap taken under the books' lock");
    let admit = traffic.find("q.held.admit_with(bytes, cap,").expect("the admission");
    assert!(at < admit);
    assert!(books.contains("crate::memory::heap::get_allocator().free_bytes()"));
    assert!(books.contains("crate::memory::heap::constants::USER_MAP_FLOOR"));
}
