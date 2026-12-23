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

//! What the boot DMA pass decided, kept for the remapping bring-up: the
//! functions blocked, and the ranges mapped for the framebuffer's owner.

use super::MAX_WINDOWS;
use spin::Mutex;

/// Segment, bus and devfn.
pub type Key = (u16, u8, u8);

const MAX_BLOCKED: usize = 256;
/// The owner's RMRRs and its scanout.
pub const MAX_RANGES: usize = MAX_WINDOWS + 1;

struct Kept {
    blocked: [Key; MAX_BLOCKED],
    count: usize,
    /// More were blocked than kept: every function but the owner reads as
    /// blocked.
    overflow: bool,
    owner: Option<Key>,
    ranges: [(u64, u64); MAX_RANGES],
    mapped: usize,
}

static KEPT: Mutex<Kept> = Mutex::new(Kept {
    blocked: [(0, 0, 0); MAX_BLOCKED],
    count: 0,
    overflow: false,
    owner: None,
    ranges: [(0, 0); MAX_RANGES],
    mapped: 0,
});

pub(super) fn block(key: Key) {
    let mut kept = KEPT.lock();
    let n = kept.count;
    if kept.blocked[..n].contains(&key) {
        return;
    }
    if n == MAX_BLOCKED {
        kept.overflow = true;
        return;
    }
    kept.blocked[n] = key;
    kept.count = n + 1;
}

/// `[base, base + len)` for the owner's domain; a second owner is never
/// recorded, since the pass finds one or none.
pub(super) fn map(key: Key, base: u64, len: u64) {
    let mut kept = KEPT.lock();
    let n = kept.mapped;
    let Some(end) = base.checked_add(len) else { return };
    if kept.owner.is_some_and(|o| o != key) || n == MAX_RANGES {
        return;
    }
    kept.owner = Some(key);
    kept.ranges[n] = (base, end);
    kept.mapped = n + 1;
}

/// Whether the pass kept `key` out of every domain.
pub fn blocked(key: Key) -> bool {
    let kept = KEPT.lock();
    kept.blocked[..kept.count].contains(&key) || (kept.overflow && kept.owner != Some(key))
}

/// The `[start, end)` ranges the pass gave `key`'s domain, and how many;
/// none unless it owns the framebuffer.
pub fn owner_ranges(key: Key) -> ([(u64, u64); MAX_RANGES], usize) {
    let kept = KEPT.lock();
    if kept.owner == Some(key) {
        (kept.ranges, kept.mapped)
    } else {
        ([(0, 0); MAX_RANGES], 0)
    }
}
