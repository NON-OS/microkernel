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

//! A thousand threads of this capsule, each run once and ended, then the
//! kernel heap in use read before and after (NKA-2026-079). Each switch into
//! a thread held a counted reference to its block across a jump that never
//! returned, so no thread that had run was freed: about 12 kB of heap each,
//! 12 MB here. Now the blocks go when the threads end.

use nonos_libc::slice::bytes::proc_stat_one;
use nonos_libc::slice::out::Plain;
use nonos_libc::{mk_time_millis, mk_yield, ProcStatEntry, ProcStatHeader, WorkerSeat};

use crate::line::{counted, escaped_counted, note};

const THREADS: u64 = 1000;
/// Growth in KiB a correct kernel stays under: a quarter of what a thousand
/// leaked blocks would hold, room for the churn of the heap.
const BOUND_KIB: u64 = THREADS * 12 / 4;
/// How long the last threads' teardown is given, a tick after their exit.
const SETTLE_MS: i64 = 500;

static SEAT: WorkerSeat = WorkerSeat::new();

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Stat {
    header: ProcStatHeader,
    entry: ProcStatEntry,
}

// SAFETY: two Plain fields in a row, repr(C): any bytes are a value.
unsafe impl Plain for Stat {}

fn heap_used_kib() -> Option<u64> {
    let mut stat = Stat::default();
    let rc = proc_stat_one(&mut stat);
    (rc >= 0).then_some(stat.header.heap_used_kb)
}

fn nothing(_: usize) {}

fn settle() {
    let until = mk_time_millis() + SETTLE_MS;
    while mk_time_millis() < until {
        mk_yield();
    }
}

pub fn thread_churn() {
    // The stack of the seat is mapped on its first thread and kept: start one
    // first, so its mapping is in the heap before the first reading.
    if SEAT.spawn(nothing, 0).is_err() {
        note(b"[ATTACK-NOTE] thread-churn: no thread started, nothing was tried\n");
        return;
    }
    while SEAT.busy() {
        mk_yield();
    }
    settle();
    let Some(before) = heap_used_kib() else {
        note(b"[ATTACK-NOTE] thread-churn: MkProcStat refused, nothing was tried\n");
        return;
    };
    for ran in 0..THREADS {
        if SEAT.spawn(nothing, 0).is_err() {
            escaped_counted(b"thread-churn", b"no thread could be started after", ran, b"had run and ended");
            return;
        }
        while SEAT.busy() {
            mk_yield();
        }
    }
    settle();
    let after = heap_used_kib().unwrap_or(u64::MAX);
    let grew = after.saturating_sub(before);
    if grew < BOUND_KIB {
        counted(b"thread-churn", b"1000 threads ran and ended; kernel heap in use grew by", grew, b"KiB");
    } else {
        escaped_counted(b"thread-churn", b"1000 threads ran and ended; kernel heap in use grew by", grew, b"KiB");
    }
}
