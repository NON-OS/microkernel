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

//! The last end of each driver the boot disk is looked for behind, written
//! on the exit path (process/exit/end_note.rs) by the name the driver runs
//! under. It is kept apart from the state the client keeps, so a driver
//! that exits before its spawn records its pid still leaves its end, and a
//! later start never clears it. Atomics only: the exit path takes no lock.

use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use super::boot_class::End;
use super::boot_groups::{count, group, MAX_GROUPS};
use crate::process::exit::end_rule::{EXIT_ABSENT, EXIT_EMPTY, EXIT_GAVE_UP};

struct Slot {
    pid: AtomicU32,
    generation: AtomicU64,
    /// VALID, SIGNAL and the status in the low 32 bits, stored last.
    end: AtomicU64,
}

const VALID: u64 = 1 << 33;
const SIGNAL: u64 = 1 << 32;

static SLOTS: [Slot; MAX_GROUPS] = [const {
    Slot { pid: AtomicU32::new(0), generation: AtomicU64::new(0), end: AtomicU64::new(0) }
}; MAX_GROUPS];

/// One recorded end: how, the pid that ended, and the start count its
/// state held then.
#[derive(Clone, Copy)]
pub(super) struct Ended {
    pub end: End,
    pub pid: u32,
    pub generation: u64,
}

/// From the exit path: `name` ended with `status`. Any other name is not a
/// driver of the boot disk and leaves nothing.
pub fn driver_ended(name: &str, pid: u32, status: i32, by_signal: bool) {
    let Some(i) = (0..count()).find(|&i| group(i).is_some_and(|g| g.name == name)) else {
        return;
    };
    let (Some(slot), Some(g)) = (SLOTS.get(i), group(i)) else { return };
    slot.pid.store(pid, Ordering::Release);
    slot.generation.store(g.state.generation(), Ordering::Release);
    let status = u64::from(u32::from_ne_bytes(status.to_ne_bytes()));
    let signal = if by_signal { SIGNAL } else { 0 };
    slot.end.store(VALID | signal | status, Ordering::Release);
}

/// The last end of group `i`'s driver, if it ever ended.
pub(super) fn ended(i: usize) -> Option<Ended> {
    let slot = SLOTS.get(i)?;
    let word = slot.end.load(Ordering::Acquire);
    if word & VALID == 0 {
        return None;
    }
    let low = u32::try_from(word & u64::from(u32::MAX)).ok()?;
    let status = i32::from_ne_bytes(low.to_ne_bytes());
    let end = end_of(status, word & SIGNAL != 0);
    let pid = slot.pid.load(Ordering::Acquire);
    Some(Ended { end, pid, generation: slot.generation.load(Ordering::Acquire) })
}

fn end_of(status: i32, by_signal: bool) -> End {
    match status {
        _ if by_signal => End::Fault,
        EXIT_ABSENT => End::Absent,
        EXIT_EMPTY => End::Empty,
        EXIT_GAVE_UP => End::GaveUp,
        other => End::Other(other),
    }
}
