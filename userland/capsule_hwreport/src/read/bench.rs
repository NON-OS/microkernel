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

//! Memory bandwidth, measured in the memory of this capsule over a buffer
//! larger than any last-level cache the report is likely to meet. A pass
//! is repeated until a quarter second has gone by, so a millisecond clock
//! times it to within a few parts in a hundred; the runs go in the line.
//!
//! `mem-read` is the bytes of the buffer read once a pass. `mem-copy` is the
//! bytes copied a pass, from the first half of the buffer to its second: each
//! byte copied is read once and written once, and counted once.

use core::hint::black_box;

use nonos_hwreport::bench::Bench;
use nonos_libc::mk_uptime_ms;

use crate::pure::rate::mb_per_s;

pub const BYTES: usize = 64 << 20;
const MIN_MS: u64 = 250;
const MAX_RUNS: u32 = 64;
const MEM_READ: usize = 0;
const MEM_COPY: usize = 1;

fn now() -> Option<u64> {
    u64::try_from(mk_uptime_ms()).ok()
}

/// (bytes a pass, the pass) repeated; None when the clock would not answer
/// or the time was too short to give a figure.
fn timed(kind: usize, bytes: u64, mut pass: impl FnMut()) -> Option<Bench> {
    let start = now()?;
    let mut runs = 0u32;
    let mut ms = 0;
    while runs < MAX_RUNS && ms < MIN_MS {
        pass();
        runs += 1;
        ms = now()?.checked_sub(start)?;
    }
    let value = mb_per_s(bytes.checked_mul(u64::from(runs))?, ms)?;
    Some(Bench { kind, value, runs })
}

/// Both figures over `buf`, which must hold BYTES. Every page is written
/// first, so no pass is timed taking its first faults.
pub fn memory(buf: &mut [u8]) -> [Option<Bench>; 2] {
    for (i, b) in buf.iter_mut().enumerate() {
        *b = i as u8;
    }
    let read = timed(MEM_READ, buf.len() as u64, || {
        let mut sum = 0u64;
        for w in buf.chunks_exact(8) {
            sum = sum
                .wrapping_add(u64::from_le_bytes([w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]]));
        }
        black_box(sum);
    });
    let half = buf.len() / 2;
    let copy = timed(MEM_COPY, half as u64, || {
        let (from, to) = buf.split_at_mut(half);
        to[..half].copy_from_slice(&from[..half]);
        black_box(&to[0]);
    });
    [read, copy]
}
