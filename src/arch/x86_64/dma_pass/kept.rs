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

//! What the boot DMA pass decided, kept for the remapping bring-up and for
//! every claim after it: the functions blocked, whether every function but
//! the owner is (a record that could not be trusted), the framebuffer's
//! owner, and the ranges mapped for it.

use super::MAX_RMRRS;
use spin::Mutex;

/// Segment, bus and devfn.
pub type Key = (u16, u8, u8);

const MAX_BLOCKED: usize = 256;
/// The owner's RMRRs and its scanout.
pub const MAX_RANGES: usize = MAX_RMRRS + 1;

struct Kept {
    blocked: [Key; MAX_BLOCKED],
    count: usize,
    /// More were blocked than kept, or the record could not be trusted:
    /// every function but the owner reads as blocked, later ones too.
    all_but_owner: bool,
    owner: Option<Key>,
    ranges: [(u64, u64); MAX_RANGES],
    mapped: usize,
}

static KEPT: Mutex<Kept> = Mutex::new(Kept {
    blocked: [(0, 0, 0); MAX_BLOCKED],
    count: 0,
    all_but_owner: false,
    owner: None,
    ranges: [(0, 0); MAX_RANGES],
    mapped: 0,
});

/// What `block` did: kept the key by name, had it already, or had no room,
/// so every function but the owner reads as blocked from now on.
pub(super) enum Added {
    Named,
    Again,
    Full,
}

pub(super) fn block(key: Key) -> Added {
    let mut kept = KEPT.lock();
    let n = kept.count;
    if kept.blocked[..n].contains(&key) {
        return Added::Again;
    }
    if n == MAX_BLOCKED {
        kept.all_but_owner = true;
        return Added::Full;
    }
    kept.blocked[n] = key;
    kept.count = n + 1;
    Added::Named
}

/// Every function but the owner reads as blocked from now on.
pub(super) fn block_all_but(owner: Option<Key>) {
    let mut kept = KEPT.lock();
    kept.all_but_owner = true;
    if kept.owner.is_none() {
        kept.owner = owner;
    }
}

/// The framebuffer's owner; set once, since the pass finds one or none.
pub(super) fn own(key: Key) {
    let mut kept = KEPT.lock();
    if kept.owner.is_none() {
        kept.owner = Some(key);
    }
}

/// `[base, base + len)` for the owner's domain; nothing for another key.
pub(super) fn map(key: Key, base: u64, len: u64) {
    let mut kept = KEPT.lock();
    let n = kept.mapped;
    let Some(end) = base.checked_add(len) else { return };
    if kept.owner != Some(key) || n == MAX_RANGES {
        return;
    }
    kept.ranges[n] = (base, end);
    kept.mapped = n + 1;
}

/// Whether the pass kept any function out of every domain.
pub fn any_blocked() -> bool {
    let kept = KEPT.lock();
    kept.count != 0 || kept.all_but_owner
}

/// Whether the pass kept `key` out of every domain.
pub fn blocked(key: Key) -> bool {
    let kept = KEPT.lock();
    kept.blocked[..kept.count].contains(&key) || (kept.all_but_owner && kept.owner != Some(key))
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
