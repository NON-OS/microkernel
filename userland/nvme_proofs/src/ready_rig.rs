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

//! The scripted controller the ready-wait proofs run the driver's loop
//! against: CAP with a chosen CAP.TO, CSTS read as a function of simulated
//! time, and a clock that moves a set step on every read.

use core::cell::Cell;

use crate::admin::wait_ready;
use crate::constants::CSTS_RDY;
use crate::error::NvmeResult;

/// The spec's largest worst case: CAP.TO is eight bits of 500 ms units.
pub(crate) const SPEC_CEILING_MS: u64 = 255 * 500;

/// More CSTS reads than any bounded wait here needs; reaching it means the
/// loop did not end, and the scripted controller says so instead of hanging.
const READ_CEILING: u64 = 50_000_000;

pub(crate) struct Run {
    pub result: NvmeResult<()>,
    pub elapsed_ms: u64,
    pub reads: u64,
}

pub(crate) fn cap_with_to(cap: u64, to: u8) -> u64 {
    (cap & !(0xff << 24)) | ((to as u64) << 24)
}

/// Run the driver's wait against a controller with this CAP whose CSTS reads
/// `csts(ms)` at simulated time `ms`, on a clock that moves `tick` ms each
/// time it is read.
pub(crate) fn run(cap: u64, want_ready: bool, tick: u64, csts: impl Fn(u64) -> u32) -> Run {
    const START: u64 = 1_000_000;
    let now = Cell::new(START);
    let reads = Cell::new(0u64);
    let result = wait_ready(
        cap,
        want_ready,
        || {
            reads.set(reads.get() + 1);
            assert!(reads.get() < READ_CEILING, "the ready wait did not end");
            csts(now.get() - START)
        },
        || {
            let t = now.get();
            now.set(t + tick);
            Some(t)
        },
    );
    Run { result, elapsed_ms: now.get() - START, reads: reads.get() }
}

pub(crate) fn rdy(ready: bool) -> u32 {
    if ready {
        CSTS_RDY
    } else {
        0
    }
}

pub(crate) const EDGE_TO: [u8; 9] = [0, 1, 9, 10, 11, 20, 128, 254, 255];
