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
//! The kernel store calls one op made and what they cost, for the line a
//! slow op leaves (server/slow_op.rs). A persist that took seven seconds
//! said only its op and its time; this says whether the time went to the
//! first call of the boot, which picks and judges the disk, or to the
//! writes and reads after it. No crate paths, so host proofs mount it.

use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Calls, their whole time, the first one's time and the longest, in ms.
pub type Counts = [u64; 4];

/// `t` with one more call of `ms`.
pub fn noted(t: Counts, ms: u64) -> Counts {
    let first = if t[0] == 0 { ms } else { t[2] };
    [t[0] + 1, t[1].saturating_add(ms), first, t[3].max(ms)]
}

/// One process, one op at a time: vfs_pool serves its requests in turn.
struct Tally([AtomicU64; 4]);

impl Tally {
    const fn new() -> Tally {
        Tally([AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)])
    }
    fn clear(&self) {
        self.0.iter().for_each(|a| a.store(0, Relaxed));
    }
    fn note(&self, ms: u64) {
        let now = noted(self.get(), ms);
        self.0.iter().zip(now).for_each(|(a, v)| a.store(v, Relaxed));
    }
    fn get(&self) -> Counts {
        [0, 1, 2, 3].map(|i| self.0[i].load(Relaxed))
    }
}

static WRITES: Tally = Tally::new();
static READS: Tally = Tally::new();

/// An op begins: nothing counted yet.
pub fn begin() {
    WRITES.clear();
    READS.clear();
}

/// A store write took `ms`.
pub fn wrote(ms: u64) {
    WRITES.note(ms);
}

/// A store read took `ms`.
pub fn read(ms: u64) {
    READS.note(ms);
}

/// What the op so far spent in the kernel: writes, then reads, each as
/// calls, whole ms, the first call's ms and the longest.
pub fn spent() -> (Counts, Counts) {
    (WRITES.get(), READS.get())
}

/// The line for `spent`, or None when the op made no store call. Bounded:
/// ten numbers of at most twenty digits.
pub fn line(op: u16, (w, r): (Counts, Counts)) -> Option<alloc::string::String> {
    if w[0] == 0 && r[0] == 0 {
        return None;
    }
    Some(alloc::format!(
        "[VFS] slow op {op:04x} in the kernel store: {} writes {} ms (first {} ms, longest {} ms), {} reads {} ms (first {} ms, longest {} ms)\n",
        w[0], w[1], w[2], w[3], r[0], r[1], r[2], r[3]
    ))
}
