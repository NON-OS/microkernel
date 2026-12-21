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

//! What the hostile-controller proofs share: the xorshift draw, the round
//! count, and the oracles written from the spec apart from the driver (how a
//! host consumes a completion ring, the geometry a namespace allows, and what
//! bring-up records for NSID 1).

use crate::admin::{Completion, CqCursor, NamespaceIdentity};
use crate::geometry_tests::DATA_BYTES;

pub(crate) const ROUNDS: u64 = 200_000;

pub(crate) struct Rng(pub(crate) u64);

impl Rng {
    pub(crate) fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    pub(crate) fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    pub(crate) fn chance(&mut self, one_in: u64) -> bool {
        self.below(one_in) == 0
    }
}

#[derive(Debug, PartialEq)]
pub(crate) enum Outcome {
    Ok,
    Failed,
    TimedOut,
    /// CSTS.CFS outlived the reset (the disable wait only).
    Fatal,
}

/// Walk the ring as the spec says a host consumes it: stop at the first entry
/// with last pass's phase; consume every entry this pass wrote; the first one
/// naming this SQ and command id completes it. Returns the outcome, how many
/// entries were consumed, and where the cursor ends.
pub(crate) fn spec_walk(
    ring: &[Completion],
    start: CqCursor,
    sq: u16,
    cid: u16,
) -> (Outcome, usize, u16, bool) {
    let (mut head, mut phase, mut consumed) = (start.head, start.phase, 0);
    loop {
        let e = ring[head as usize];
        if (e.status & 1 != 0) != phase {
            return (Outcome::TimedOut, consumed, head, phase);
        }
        consumed += 1;
        head += 1;
        if head == start.entries {
            head = 0;
            phase = !phase;
        }
        if e.sq_id == sq && e.cid == cid {
            let outcome = if e.status >> 1 == 0 { Outcome::Ok } else { Outcome::Failed };
            return (outcome, consumed, head, phase);
        }
    }
}

pub(crate) fn spec_geometry(mdts: u8, nn: u32, page: &[u8; 4096]) -> Option<(u64, u32, u32)> {
    let nsze = u64::from_le_bytes(page[0..8].try_into().ok()?);
    let nlbaf = page[0x19];
    let flbas = page[0x1a];
    let index = (flbas & 0x0f) as usize;
    let ms = u16::from_le_bytes([page[0x80 + index * 4], page[0x81 + index * 4]]);
    let lbads = page[0x82 + index * 4];
    let usable = nn != 0
        && nsze != 0
        && matches!(lbads, 9 | 12)
        && ms == 0
        && flbas & 0x60 == 0
        && index as u16 <= nlbaf as u16;
    if !usable {
        return None;
    }
    let lba = 1u64 << lbads;
    let limit =
        if mdts == 0 || mdts >= 52 { DATA_BYTES } else { (4096u64 << mdts).min(DATA_BYTES) };
    Some((nsze, lba as u32, (limit / lba) as u32))
}

/// What bring-up records for NSID 1: absent when NN is 0, the page otherwise.
pub(crate) fn identify(nn: u32, page: &[u8; 4096]) -> NamespaceIdentity {
    if nn == 0 {
        NamespaceIdentity::absent()
    } else {
        NamespaceIdentity::parse(1, page)
    }
}
