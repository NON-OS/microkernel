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

/// Records flagged since init last scanned the table.
static UNSCANNED: AtomicU32 = AtomicU32::new(0);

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
    let mut flagged = 0u32;
    let mut flag = |p: &ProcessControlBlock| {
        if p.flags.fetch_or(ENDING, Ordering::AcqRel) & ENDING == 0 {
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
