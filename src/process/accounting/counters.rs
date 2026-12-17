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

//! Per-process counters in fixed slots keyed by pid, like the tick table.
//! Each slot answers to the one id that claimed it when it was handed out
//! (owner.rs); an id whose slot another live id holds is not counted.

use core::sync::atomic::{AtomicU64, Ordering};

use super::kind::Kind;
use super::owner::Owners;

const SLOTS: usize = 256;

static COUNTS: [[AtomicU64; Kind::COUNT]; SLOTS] =
    [const { [const { AtomicU64::new(0) }; Kind::COUNT] }; SLOTS];
static OWNERS: Owners<SLOTS> = Owners::empty();

/// One process's counters, read in one pass.
#[derive(Clone, Copy, Default)]
pub struct Snapshot {
    pub syscalls: u64,
    pub ipc_tx: u64,
    pub ipc_rx: u64,
    pub faults: u64,
    pub switches: u64,
    pub user_ticks: u64,
}

fn slot(pid: u32) -> &'static [AtomicU64; Kind::COUNT] {
    &COUNTS[Owners::<SLOTS>::slot(pid)]
}

fn zero(pid: u32) {
    for c in slot(pid) {
        c.store(0, Ordering::Relaxed);
    }
}

/// Count one event for `pid`, when it holds its slot. Pid zero is the
/// kernel before any process exists and holds none.
#[inline]
pub fn bump(pid: u32, kind: Kind) {
    if OWNERS.holds(pid) {
        slot(pid)[kind as usize].fetch_add(1, Ordering::Relaxed);
    }
}

/// The counts of `pid`, or none when it does not hold its slot. Asked
/// again after the reads, so a slot claimed anew meanwhile gives none.
pub fn snapshot(pid: u32) -> Snapshot {
    if !OWNERS.holds(pid) {
        return Snapshot::default();
    }
    let s = slot(pid);
    let at = |k: Kind| s[k as usize].load(Ordering::Relaxed);
    let counts = Snapshot {
        syscalls: at(Kind::Syscall),
        ipc_tx: at(Kind::IpcTx),
        ipc_rx: at(Kind::IpcRx),
        faults: at(Kind::Fault),
        switches: at(Kind::Switch),
        user_ticks: at(Kind::UserTick),
    };
    if OWNERS.still_holds(pid) {
        counts
    } else {
        Snapshot::default()
    }
}

/// Give `pid` its slot from zero when it is handed out; `taken` says
/// whether the id holding the slot is still live.
pub fn claim(pid: u32, taken: impl Fn(u32) -> bool) {
    OWNERS.claim(pid, taken, || zero(pid));
}

/// Free the slot of `pid` at teardown, when it holds it.
pub fn clear(pid: u32) {
    OWNERS.release(pid, || zero(pid));
}
