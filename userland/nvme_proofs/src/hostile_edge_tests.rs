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

//! The named edges of the ready wait and the completion wait, one by one.

use crate::admin::{ready_timeout_ms, Completion, CqCursor};
use crate::completion_tests::{entry, ok_status, wait_on, RINGS};
use crate::constants::{CSTS_CFS, CSTS_RDY};
use crate::error::NvmeError;
use crate::hostile_rig::Outcome;
use crate::ready_rig::{cap_with_to, run};

#[test]
fn named_ready_wait_boundaries() {
    // (what, CAP.TO, waiting for RDY =, CSTS at ms, outcome)
    type Csts = fn(u64) -> u32;
    let cases: [(&str, u8, bool, Csts, Outcome); 12] = [
        ("CAP.TO 0, enable, CSTS never flips", 0, true, |_| 0, Outcome::TimedOut),
        ("CAP.TO 0, disable, CSTS never flips", 0, false, |_| CSTS_RDY, Outcome::TimedOut),
        ("CAP.TO 255, enable, CSTS never flips", 255, true, |_| 0, Outcome::TimedOut),
        ("CAP.TO 255, disable, CSTS never flips", 255, false, |_| CSTS_RDY, Outcome::TimedOut),
        ("CAP.TO 0, ready at once", 0, true, |_| CSTS_RDY, Outcome::Ok),
        ("CFS with RDY set while enabling", 20, true, |_| CSTS_CFS | CSTS_RDY, Outcome::Failed),
        ("CFS that never clears while disabling", 20, false, |_| CSTS_CFS, Outcome::Fatal),
        ("all ones while enabling", 20, true, |_| u32::MAX, Outcome::Failed),
        ("all ones while disabling", 20, false, |_| u32::MAX, Outcome::Failed),
        (
            "CFS raised after a second of waiting",
            20,
            true,
            |ms| if ms < 1_000 { 0 } else { CSTS_CFS },
            Outcome::Failed,
        ),
        (
            "ready 1 ms before CAP.TO 20 runs out",
            20,
            true,
            |ms| if ms < 9_999 { 0 } else { CSTS_RDY },
            Outcome::Ok,
        ),
        (
            "ready 1 ms after CAP.TO 20 runs out",
            20,
            true,
            |ms| if ms < 10_001 { 0 } else { CSTS_RDY },
            Outcome::TimedOut,
        ),
    ];
    for (what, to, want, csts, expect) in cases {
        let cap = cap_with_to(u64::MAX, to);
        let r = run(cap, want, 1, csts);
        let got = match r.result {
            Ok(()) => Outcome::Ok,
            Err(NvmeError::UnsupportedController) => Outcome::Failed,
            Err(NvmeError::ControllerTimeout) => Outcome::TimedOut,
            Err(NvmeError::ControllerFatal) => Outcome::Fatal,
            Err(e) => panic!("{what}: {e:?}"),
        };
        assert_eq!(got, expect, "{what}");
        assert!(r.elapsed_ms <= ready_timeout_ms(cap) + 2, "{what}: ran to {} ms", r.elapsed_ms);
    }
}

#[test]
fn named_completion_boundaries() {
    // (what, SQ the command was issued on, the entry at the head, outcome)
    let ok = ok_status(true);
    let cases: [(&str, u16, Completion, Outcome); 12] = [
        ("phase tag from the last pass", 0, entry(5, 0, 1, ok_status(false)), Outcome::TimedOut),
        ("command id one past the issued one", 0, entry(6, 0, 1, ok), Outcome::TimedOut),
        ("command id zero", 1, entry(0, 1, 1, ok), Outcome::TimedOut),
        ("SQ id 1 on the admin queue", 0, entry(5, 1, 1, ok), Outcome::TimedOut),
        ("SQ id 0 on the I/O queue", 1, entry(5, 0, 1, ok), Outcome::TimedOut),
        ("success with SQ head 0xffff", 1, entry(5, 1, 0xffff, ok), Outcome::Ok),
        (
            "success with garbage in DW0 and DW1",
            0,
            Completion { dw0: !0, dw1: !0, ..entry(5, 0, 0, ok) },
            Outcome::Ok,
        ),
        ("SC 1, invalid opcode", 0, entry(5, 0, 1, ok | (1 << 1)), Outcome::Failed),
        ("SCT 7, vendor specific", 1, entry(5, 1, 1, ok | (7 << 9)), Outcome::Failed),
        ("CRD set alone", 0, entry(5, 0, 1, ok | (3 << 12)), Outcome::Failed),
        ("More set alone", 1, entry(5, 1, 1, ok | (1 << 14)), Outcome::Failed),
        ("DNR set alone", 0, entry(5, 0, 1, ok | (1 << 15)), Outcome::Failed),
    ];
    for (what, sq, e, expect) in cases {
        for entries in RINGS {
            let mut ring = vec![entry(0, 0, 0, ok_status(false)); entries as usize];
            ring[0] = e;
            let mut c = CqCursor::new(entries);
            let w = wait_on(&mut c, sq, 5, &ring, 0);
            let got = match w.result {
                Ok(()) => Outcome::Ok,
                Err(NvmeError::AdminCommandFailed) => Outcome::Failed,
                Err(NvmeError::ControllerTimeout) => Outcome::TimedOut,
                Err(err) => panic!("{what}: {err:?}"),
            };
            assert_eq!(got, expect, "{what}, {entries}-entry ring");
            assert!(c.head < entries);
        }
    }
}
