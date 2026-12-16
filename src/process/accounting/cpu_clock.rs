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

//! Which pid each CPU charges its time to, and since when (`core::cpu_time`).
//!
//! A CPU charges the pid it records from the moment it took it to the moment
//! it stops running it: a switch away, a halt, or the pid dying under it.
//! Only the CPU itself writes its record, on the switch, halt and exit
//! paths, with no other writer of the record to interleave.
//!
//! The pid recorded is one this CPU still runs: a CPU waiting after its
//! process died hands its record to no one before it leaves its tables
//! (`exit::park`). Finalize removes a block only from the drain, which waits
//! for no CPU to be on its tables where SMP tracks them (`exit::pending`) and
//! runs only at a tick from user mode or from the halt (`reclaim_at_tick`),
//! never inside these paths. At worst the last slice of a pid that left finds
//! no block and is dropped, never charged to a pid reused later.
//!
//! Charging takes the read lock of the table. The drain takes the write lock
//! from interrupt context only at a tick from user mode or with `is_idle()`
//! up: `cpu_settle` runs before `idle_enter` raises that mark, `restart` takes
//! no lock, and the switch and park paths are never idle, so a CPU never
//! spins on its own write lock while it holds the read.

use crate::process::core::cpu_time::CpuRecord;
use crate::process::core::PROCESS_TABLE;
use crate::smp::MAX_CPUS;

static RECORDS: [CpuRecord; MAX_CPUS] = [const { CpuRecord::unset() }; MAX_CPUS];

fn record() -> Option<&'static CpuRecord> {
    RECORDS.get(crate::smp::cpu_id())
}

/// Charge the pid this CPU recorded up to now, and record `pid` from now on;
/// 0 records no one. Answers the pid recorded before.
pub(crate) fn cpu_hand_to(pid: u32) -> u32 {
    let Some(record) = record() else { return 0 };
    let (before, ran) = record.hand_to(pid, crate::time::now_ns());
    if before != 0 {
        PROCESS_TABLE.charge_cpu(before, ran);
    }
    before
}

/// The switch `cpu_hand_to` recorded did not happen: this CPU ran `pid`, the
/// pid it answered, all along.
pub(crate) fn cpu_hand_back(pid: u32) {
    if let Some(record) = record() {
        record.hand_back(pid);
    }
}

/// Charge the pid this CPU records up to now, and go on charging it.
pub(crate) fn cpu_settle() {
    if let Some(record) = record() {
        cpu_hand_to(record.pid());
    }
}

/// A halt this CPU settled before is over.
pub(super) fn restart() {
    if let Some(record) = record() {
        record.restart(crate::time::now_ns());
    }
}
