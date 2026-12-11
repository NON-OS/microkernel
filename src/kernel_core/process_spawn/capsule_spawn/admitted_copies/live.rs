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

//! Copies of one admitted program alive now, counted afresh from the process
//! table as the spawn bounds count children (child_limits.rs), so nothing is
//! held to leak: a copy that ends stops counting the moment the table says
//! so. A copy is a process the copy install created (core/copy_mark.rs),
//! attested under the measurement of that program; the original is not one.

use alloc::collections::BTreeMap;
use spin::Mutex;

use super::copy_rule::take_slot;
use crate::process::{ProcessState, PROCESS_TABLE};

/// Slots taken by copy spawns not yet returned, per measurement. A copy is
/// counted by its slot from before its process exists until its spawn
/// returns, and by its attest record from the end of its install: for a
/// moment both, never neither, so the count only ever errs high.
static IN_FLIGHT: Mutex<BTreeMap<[u8; 32], usize>> = Mutex::new(BTreeMap::new());

/// A slot for one copy of the program `measured` measures, held while it is
/// spawned and given back when this is dropped.
pub(crate) struct Slot([u8; 32]);

/// A slot when fewer than MAX_LIVE_COPIES copies are alive or being
/// spawned, counted and taken under one lock.
pub(crate) fn take(measured: &[u8; 32]) -> Option<Slot> {
    let mut in_flight = IN_FLIGHT.lock();
    let taken = in_flight.get(measured).copied().unwrap_or(0);
    if !take_slot(live_copies(measured), taken) {
        return None;
    }
    *in_flight.entry(*measured).or_insert(0) += 1;
    Some(Slot(*measured))
}

impl Drop for Slot {
    fn drop(&mut self) {
        let mut in_flight = IN_FLIGHT.lock();
        if let Some(n) = in_flight.get_mut(&self.0) {
            *n -= 1;
            if *n == 0 {
                in_flight.remove(&self.0);
            }
        }
    }
}

/// The label every copy is created under (from_vfs/load/copy_child.rs).
pub(crate) const COPY_PREFIX: &str = "copy.";

pub(crate) fn live_copies(measured: &[u8; 32]) -> usize {
    let mut n = 0;
    for p in PROCESS_TABLE.get_all_processes() {
        let leader = p.tgid.load(core::sync::atomic::Ordering::Relaxed) == p.pid;
        let ended =
            matches!(*p.state.lock(), ProcessState::Zombie(_) | ProcessState::Terminated(_));
        let copy = crate::process::core::copy_mark::is_copy(&p);
        if !leader || ended || !copy {
            continue;
        }
        let attested = crate::security::attest_registry::attested_of(p.pid);
        if attested.is_some_and(|a| &a.measurement == measured) {
            n += 1;
        }
    }
    n
}
