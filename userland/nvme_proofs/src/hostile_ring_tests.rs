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

//! A completion ring the controller filled at random, entries leaning toward
//! the awaited SQ and command id and toward a clean status: the driver's wait
//! consumes it as the spec says a host does, and its cursor stays in range.

use crate::admin::{Completion, CqCursor, DEADLINE_CHECK_SPINS};
use crate::completion_tests::{ok_status, wait_on, RINGS};
use crate::error::NvmeError;
use crate::hostile_rig::{spec_walk, Outcome, Rng, ROUNDS};

#[test]
fn a_hostile_ring_is_consumed_as_the_spec_says() {
    let mut r = Rng(0x0c0f_fee0_dead_c0de);
    // Completed, failed, timed out.
    let mut seen = [0u64; 3];
    for round in 0..ROUNDS {
        // A completion ring the controller filled at random, entries leaning
        // toward this SQ and command id and toward a clean status. Half the
        // rounds plant the awaited command at the head with this pass's
        // phase.
        let entries = RINGS[r.below(4) as usize];
        let sq = r.below(2) as u16;
        let cid = r.next() as u16;
        let mut ring: Vec<Completion> = (0..entries)
            .map(|_| {
                let v = r.next();
                let mut e = Completion {
                    dw0: v as u32,
                    dw1: (v >> 32) as u32,
                    sq_head: (v >> 7) as u16,
                    sq_id: if v & 0x300 == 0 { sq } else { (v >> 23) as u16 & 3 },
                    cid: if v & 0xc00 == 0 { cid } else { (v >> 40) as u16 },
                    status: (v >> 48) as u16,
                };
                if v & 0x3000 == 0 {
                    e.status &= 1;
                }
                e
            })
            .collect();
        let mut cursor = CqCursor::new(entries);
        cursor.head = r.below(entries as u64) as u16;
        cursor.phase = r.chance(2);
        if r.chance(2) {
            let at = cursor.head as usize;
            ring[at].sq_id = sq;
            ring[at].cid = cid;
            ring[at].status = (ring[at].status & !1) | ok_status(cursor.phase);
        }
        let start = cursor;
        let (outcome, consumed, head, phase) = spec_walk(&ring, start, sq, cid);
        let w = wait_on(&mut cursor, sq, cid, &ring, 0);
        let got = match w.result {
            Ok(()) => Outcome::Ok,
            Err(NvmeError::AdminCommandFailed) => Outcome::Failed,
            Err(NvmeError::ControllerTimeout) => Outcome::TimedOut,
            Err(e) => panic!("the completion wait failed with {e:?}"),
        };
        assert_eq!(got, outcome, "round {round}");
        assert_eq!(w.rung.len(), consumed, "round {round}");
        assert_eq!((cursor.head, cursor.phase), (head, phase), "round {round}");
        assert!(cursor.head < entries);
        if outcome == Outcome::TimedOut {
            assert_eq!(w.reads, DEADLINE_CHECK_SPINS as u64 + 1, "and a last look");
        }
        seen[got as usize] += 1;
    }
    // Every branch was reached often enough to mean something.
    for (i, n) in seen.iter().enumerate() {
        assert!(*n > ROUNDS / 100, "branch {i} reached only {n} times");
    }
}
