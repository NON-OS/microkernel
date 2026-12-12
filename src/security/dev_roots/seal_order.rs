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

//! The order of sealed lists, pure: which roots a seal holds and its
//! generation are read together, under the table lock, so the list with
//! the higher generation always holds the later table; and the list kept
//! for the shell is only ever replaced by a newer one. Two seals racing on
//! two cores (an enrol adding one root while Settings removes another)
//! therefore leave the later table kept, whichever HMAC finishes last.
//! Names only sibling files, so kernel_proofs runs it on the host.

use core::sync::atomic::{AtomicU64, Ordering};

use super::release_rule::{Pin, APP_MAX, MAX_RELEASE};
use super::table::Table;

const NO_PIN: Pin = Pin { caps: 0, release: 0, app: [0; APP_MAX], app_len: 0 };

/// The release roots of one table, in slot order, and the generation they
/// are sealed under.
pub(super) struct Snapshot {
    pub held: [([u8; 32], Pin); MAX_RELEASE],
    pub n: usize,
    pub generation: u64,
}

/// The release roots `table` holds and the next generation of `counter`.
/// The caller passes the table through its lock guard, so no change to the
/// table falls between reading the roots and taking the generation.
pub(super) fn snapshot(table: &Table, counter: &AtomicU64) -> Snapshot {
    let mut held = [([0u8; 32], NO_PIN); MAX_RELEASE];
    let mut n = 0;
    for s in table.roots.iter().filter(|s| s.used) {
        // The table holds no more than MAX_RELEASE (table::release_full).
        if let (Some(pin), true) = (s.pin, n < MAX_RELEASE) {
            held[n] = (s.root, pin);
            n += 1;
        }
    }
    let generation = counter.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
    Snapshot { held, n, generation }
}

/// Whether a list of generation `offered` replaces the one kept, of
/// generation `kept`: only a newer list does, so a seal that finishes
/// after a later one never puts its older table back.
pub(super) fn replaces(kept: Option<u64>, offered: u64) -> bool {
    kept.map_or(true, |g| offered > g)
}
