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

use super::thread_room::{has_thread_room, MAX_GROUP_THREADS, MAX_TASKS, THREAD_HEAP};

const MIB: usize = 1 << 20;
const FLOOR: usize = 16 * MIB;
/// What a thread that ran held of the heap, as the audit measured it.
const BLOCK: usize = 12 * 1024;

/// One capsule spawning threads that stay alive until refused, on a heap
/// with `free` bytes and a machine with `others` tasks besides: how many it
/// made and the heap free bytes after.
fn flood(mut free: usize, others: usize) -> (usize, usize) {
    let mut made = 1; // the capsule itself
    while has_thread_room(made, others + made, free, FLOOR) {
        made += 1;
        free -= BLOCK;
    }
    (made, free)
}

#[test]
fn the_audits_flood_stops_at_a_bound_with_the_heap_kept() {
    for free_mib in 0..=256 {
        let free = free_mib * MIB;
        let (made, left) = flood(free, 80);
        assert!(made <= MAX_GROUP_THREADS, "{free_mib} MiB free: {made} tasks in one group");
        if free >= FLOOR + THREAD_HEAP {
            assert!(left >= FLOOR, "{free_mib} MiB free: {left} left");
        } else {
            assert_eq!(made, 1, "{free_mib} MiB free: under the floor no thread is made");
        }
    }
}

#[test]
fn many_groups_together_stop_at_the_machine_bound() {
    let mut all = 0usize;
    for _group in 0..64 {
        let mut group = 0usize;
        while has_thread_room(group, all, usize::MAX, FLOOR) {
            group += 1;
            all += 1;
        }
    }
    assert_eq!(all, MAX_TASKS);
}

#[test]
fn every_edge_of_the_rule() {
    let roomy = FLOOR + THREAD_HEAP;
    assert!(has_thread_room(MAX_GROUP_THREADS - 1, MAX_TASKS - 1, roomy, FLOOR));
    assert!(!has_thread_room(MAX_GROUP_THREADS, 0, roomy, FLOOR));
    assert!(!has_thread_room(0, MAX_TASKS, roomy, FLOOR));
    assert!(!has_thread_room(0, 0, roomy - 1, FLOOR));
    assert!(!has_thread_room(0, 0, usize::MAX, usize::MAX), "a floor that overflows refuses");
}

#[test]
fn the_kernel_asks_before_it_builds_and_answers_eagain() {
    let spawn = include_str!("../../../../src/process/core/table/thread_spawn.rs");
    let ask = spawn.find("room_for_thread(&parent)?;").expect("the room is asked");
    for step in ["allocate_tid()", "build_pcb(", "PROCESS_TABLE.add(pcb)"] {
        assert!(ask < spawn.find(step).expect(step), "{step} before the room is asked");
    }
    let sys = include_str!("../../../../src/syscall/microkernel/process/thread.rs");
    assert!(sys.contains("Err(crate::process::core::NO_THREAD_ROOM) => ERRNO_AGAIN,"));
}
