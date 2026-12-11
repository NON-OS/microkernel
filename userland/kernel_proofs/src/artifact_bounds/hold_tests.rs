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

//! What the calls that copy capsule artifacts hold together (NKA-2026-001):
//! the audit run, threads of one capsule each starting a call at its
//! bound, against a heap modelled as the bytes it has free. Before, every
//! call was admitted and the heap reached its floor; now the calls in
//! flight stay within IN_FLIGHT_MAX and the heap keeps its floor.

use super::bounds::{
    call_bytes, hold_admitted, Artifact, ARGS_MAX, CALL_MAX, ELF_MAX, IN_FLIGHT_MAX, RECORD_MAX,
    TRAILER_MAX,
};

const MIB: usize = 1024 * 1024;
const FLOOR: usize = 16 * MIB;

fn biggest() -> [(Artifact, u32); 5] {
    [
        (Artifact::Elf, ELF_MAX as u32),
        (Artifact::Cert, RECORD_MAX as u32),
        (Artifact::Manifest, RECORD_MAX as u32),
        (Artifact::Trailer, TRAILER_MAX as u32),
        (Artifact::Args, ARGS_MAX as u32),
    ]
}

/// Start `sizes` calls side by side on a heap with `heap` bytes free; none
/// ends before the last starts. The free bytes of the heap after the admitted
/// copies, and how many were admitted.
fn side_by_side(heap: usize, sizes: &[usize]) -> (usize, usize) {
    let (mut free, mut held, mut admitted) = (heap, 0usize, 0usize);
    for &total in sizes {
        if hold_admitted(held, total, free, FLOOR) {
            held += total;
            free -= total;
            admitted += 1;
        }
    }
    (free, admitted)
}

#[test]
fn the_audits_five_threads_leave_the_floor() {
    let call = call_bytes(&biggest());
    assert_eq!(call, CALL_MAX);
    // The 64 MiB bootstrap heap, every byte free: the most the calls can have.
    let (free, admitted) = side_by_side(64 * MIB, &[call; 5]);
    assert_eq!(admitted, 2);
    assert!(free >= FLOOR, "{free} bytes left");
}

#[test]
fn every_pattern_of_six_calls_on_every_heap_keeps_both_bounds() {
    let small = call_bytes(&[(Artifact::Elf, 64 * 1024), (Artifact::Cert, 2048)]);
    for heap in (0..=96).map(|m| m * MIB) {
        for pattern in 0u32..64 {
            let sizes: Vec<usize> =
                (0..6).map(|i| if pattern >> i & 1 == 1 { CALL_MAX } else { small }).collect();
            let (free, _) = side_by_side(heap, &sizes);
            let held = heap - free;
            assert!(held <= IN_FLIGHT_MAX, "heap {heap} pattern {pattern:06b}: {held} held");
            assert!(free >= FLOOR || held == 0, "heap {heap} pattern {pattern:06b}: {free} free");
        }
    }
}

#[test]
fn a_length_past_its_bound_counts_at_its_bound() {
    // The copy refuses it with EINVAL; the reservation must not overflow or
    // refuse it first with ENOMEM.
    assert_eq!(call_bytes(&[(Artifact::Elf, u32::MAX)]), ELF_MAX);
    assert_eq!(call_bytes(&[(Artifact::Args, 0)]), 0);
}

#[test]
fn the_rule_refuses_at_each_edge_and_never_overflows() {
    assert!(hold_admitted(0, CALL_MAX, CALL_MAX + FLOOR, FLOOR));
    assert!(!hold_admitted(0, CALL_MAX, CALL_MAX + FLOOR - 1, FLOOR));
    assert!(hold_admitted(IN_FLIGHT_MAX - CALL_MAX, CALL_MAX, usize::MAX, FLOOR));
    assert!(!hold_admitted(IN_FLIGHT_MAX - CALL_MAX + 1, CALL_MAX, usize::MAX, FLOOR));
    assert!(!hold_admitted(usize::MAX, 1, usize::MAX, 0));
    assert!(!hold_admitted(0, 1, 0, 0));
}
