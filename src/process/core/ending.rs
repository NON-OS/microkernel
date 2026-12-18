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

//! The ending flag of a thread group (ADR 0006, the tool children page). A
//! thread whose context the resume refuses, or whose entry fails, was left
//! Terminated with no teardown, and the other threads of its group ran on
//! with its caps. Its group is flagged instead, its state left live: a
//! flagged record is never resumed, and init tears it down
//! (`exit::end_flagged`). Init and its threads keep the old behaviour, as
//! does an entry that failed with the tables of the process loaded
//! (`entered.rs`, `mark_failed_on_tables`).

use core::sync::atomic::{fence, AtomicU32, Ordering};

use super::{ProcessControlBlock, PROCESS_TABLE};

/// A PCB flag bit: 59 is COPY, 60 INSTALLING.
pub(crate) const ENDING: u64 = 1 << 58;
/// Set with ENDING, cleared once by the finalize: the record is in `LIVE`.
const COUNTED: u64 = 1 << 57;

/// Records flagged since init last scanned the table.
static UNSCANNED: AtomicU32 = AtomicU32::new(0);
/// Records flagged and not yet finalized, and one more while a group is
/// being flagged: every syscall reads it before it looks up its own record.
static LIVE: AtomicU32 = AtomicU32::new(0);

/// Whether the group of `pcb` is being ended.
pub(crate) fn is_ending(pcb: &ProcessControlBlock) -> bool {
    pcb.flags.load(Ordering::Acquire) & ENDING != 0
}

/// Flags the group of `pcb`, its leader first, then each member, and has
/// init scan the table. False, nothing flagged, for init, a thread of init
/// or a record with no group. Allocates nothing and takes no state lock: it
/// runs on the switch path, which an interrupt may have entered.
pub(crate) fn flag_group(pcb: &ProcessControlBlock) -> bool {
    let group = pcb.thread_group_id();
    if pcb.pid <= 1 || group <= 1 {
        return false;
    }
    // Raised before any flag, so a syscall that reads 0 sees no flag set.
    LIVE.fetch_add(1, Ordering::SeqCst);
    let mut flagged = 0u32;
    let mut flag = |p: &ProcessControlBlock| {
        // COUNTED only with a new flag: a record init took out of the count
        // and left in the table never gets it back from a later walk.
        if p.flags.fetch_or(ENDING, Ordering::AcqRel) & ENDING == 0 {
            p.flags.fetch_or(COUNTED, Ordering::AcqRel);
            flagged = flagged.saturating_add(1);
        }
    };
    PROCESS_TABLE.each(|p| {
        if p.pid == group {
            flag(p);
        }
    });
    // A thread spawn inserts, then reads the flag of the leader; this stores
    // that flag, then reads the table. Without a full fence on both sides
    // each could miss the other, and the new thread run on unflagged.
    fence(Ordering::SeqCst);
    PROCESS_TABLE.each(|p| {
        if p.pid != group && p.thread_group_id() == group {
            flag(p);
        }
    });
    flag(pcb);
    LIVE.fetch_add(flagged, Ordering::SeqCst);
    LIVE.fetch_sub(1, Ordering::SeqCst);
    if flagged > 0 {
        UNSCANNED.fetch_add(flagged, Ordering::AcqRel);
        crate::userspace::init::raise_for_ending();
    }
    true
}

/// Whether a record was flagged since init last scanned.
pub(crate) fn unscanned() -> bool {
    UNSCANNED.load(Ordering::Acquire) != 0
}

/// Init takes the count before it scans: a record flagged after this is
/// counted again, and the next pass of init finds it.
pub(crate) fn begin_scan() -> bool {
    UNSCANNED.swap(0, Ordering::AcqRel) != 0
}

/// Whether the record of the calling thread is flagged. A syscall asks it
/// on its way back to user, which a flagged thread never reaches.
pub(crate) fn current_is_ending() -> bool {
    LIVE.load(Ordering::SeqCst) != 0
        && crate::process::current_process().is_some_and(|p| is_ending(&p))
}

/// The finalize of `pcb`, once: a flagged record leaves `LIVE`.
pub(crate) fn forget(pcb: &ProcessControlBlock) {
    if pcb.flags.fetch_and(!COUNTED, Ordering::AcqRel) & COUNTED != 0 {
        LIVE.fetch_sub(1, Ordering::SeqCst);
    }
}
