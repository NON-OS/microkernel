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

//! Whether a process is still being installed by the spawn that created it.
//!
//! A capsule spawn creates the process, then loads its image, gives it its
//! stacks and caps, and publishes it: its endpoints, its inboxes, its
//! attestation record and its place in the run queue. A kill can land at any
//! point in that sequence. Teardown then runs at once, and the later steps of
//! the spawn publish names and records for a process that is already a
//! zombie. Finalizing it in that window would free its pid for reuse, and the
//! late names and records would then speak for whichever process got the pid
//! next.
//!
//! The flag is set on the PCB before the process enters the table, so there
//! is no moment a kill can reach it unflagged. Finalize leaves a flagged
//! process queued; the spawn clears the flag once it has either published a
//! live process or taken back what it published for a dead one
//! (`capsule_spawn/runner/install/install.rs`).

use core::sync::atomic::Ordering;

use super::pcb::ProcessControlBlock;

/// A PCB flag bit: 63 is CONTINUED, 62 the released tables, 61 the system tier.
pub(crate) const INSTALLING: u64 = 1 << 60;

/// Whether the spawn that created this process has not yet let it go.
pub(crate) fn is_installing(pcb: &ProcessControlBlock) -> bool {
    pcb.flags.load(Ordering::Acquire) & INSTALLING != 0
}

/// The spawn lets the process go: finalize may now free it and its pid.
pub(crate) fn installed(pid: u32) {
    let clear = |pcb: &alloc::sync::Arc<ProcessControlBlock>| {
        pcb.flags.fetch_and(!INSTALLING, Ordering::AcqRel)
    };
    let _ = crate::process::with_process(pid, clear);
}
