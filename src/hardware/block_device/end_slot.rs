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
//! under, or by init when it could not spawn the driver or left it out
//! (userspace/init/capsule_boot/run.rs). It is kept apart from the state
//! the client keeps, so a driver that exits before its spawn records its
//! pid still leaves its end, and a later start never clears it. Atomics
//! only: the exit path takes no lock. An end is read only once it is bound
//! to the pid init spawned (end_word.rs).

use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use super::boot_class::End;
use super::boot_groups::{count, group, MAX_GROUPS};
use super::end_word::{believed, end_of, pack, unpack, Codes, Rec};
use crate::process::exit::end_rule::{EXIT_ABSENT, EXIT_EMPTY, EXIT_GAVE_UP};
use crate::services::lifecycle::CapsuleState;

struct Slot {
    /// The end, packed (end_word.rs).
    end: AtomicU64,
    /// The pid of the end once it was seen to be the spawned one.
    bound: AtomicU32,
}

static SLOTS: [Slot; MAX_GROUPS] =
    [const { Slot { end: AtomicU64::new(0), bound: AtomicU32::new(0) } }; MAX_GROUPS];

const CODES: Codes = Codes { absent: EXIT_ABSENT, empty: EXIT_EMPTY, gave_up: EXIT_GAVE_UP };

/// One believed end: how, and the pid that ended (0 for a spawn refused).
#[derive(Clone, Copy)]
pub(super) struct Ended {
    pub end: End,
    pub pid: u32,
}

/// From the exit path: `name` ended with `status`. Any other name is not a
/// driver of the boot disk and leaves nothing.
pub fn driver_ended(name: &str, pid: u32, status: i32, by_signal: bool) {
    let Some(i) = (0..count()).find(|&i| group(i).is_some_and(|g| g.name == name)) else {
        return;
    };
    let rec = Rec { pid, status, by_signal, refused: false, left_out: false };
    write(i, rec, group(i).map_or(0, |g| g.state.pid()));
}

/// From init: the driver whose state is `state` was not spawned, refused
/// by its trust checks (`left_out` false) or left out by choice.
pub fn spawn_refused(state: &'static CapsuleState, left_out: bool) {
    let Some(i) = (0..count()).find(|&i| group(i).is_some_and(|g| core::ptr::eq(g.state, state)))
    else {
        return;
    };
    let rec = Rec { pid: 0, status: 0, by_signal: false, refused: !left_out, left_out };
    write(i, rec, 0);
}

fn write(i: usize, rec: Rec, spawned: u32) {
    let Some(slot) = SLOTS.get(i) else { return };
    slot.end.store(pack(rec), Ordering::Release);
    if rec.pid != 0 && rec.pid == spawned {
        slot.bound.store(rec.pid, Ordering::Release);
    }
}

/// The last end of group `i`'s driver, if it ever ended as the driver init
/// spawned; `spawned` is the pid its state holds now, read before any
/// liveness check clears it.
pub(super) fn ended(i: usize, spawned: u32) -> Option<Ended> {
    let slot = SLOTS.get(i)?;
    let rec = unpack(slot.end.load(Ordering::Acquire))?;
    if !believed(&rec, spawned, slot.bound.load(Ordering::Acquire)) {
        return None;
    }
    if rec.pid != 0 && rec.pid == spawned {
        slot.bound.store(rec.pid, Ordering::Release);
    }
    let end = match rec {
        Rec { refused: true, .. } => End::Refused,
        Rec { left_out: true, .. } => End::LeftOut,
        r => end_of(r.status, r.by_signal, &CODES),
    };
    Some(Ended { end, pid: rec.pid })
}
