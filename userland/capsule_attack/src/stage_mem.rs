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

//! What the stage tests read of the machine between their rounds: the free
//! frames, the kernel heap in use and the CPUs online, from the header of
//! `MkProcStat`. The kernel prints the exact figures in its
//! `[STAGE] idle free=F low=L entries=0 lost=X` line, which the boot lane
//! reads; these readings let each test judge itself on this side too.

use core::mem::{offset_of, size_of};

use nonos_libc::{mk_idle_ms, mk_proc_stat, mk_uptime_ms, ProcStatEntry, ProcStatHeader};

/// What other processes take and give back while a test runs, in frames:
/// a quarter of one run of `stage_pad`, so one run kept is never within it.
pub const SLACK_FRAMES: u64 = 1_024;
/// The same for the kernel heap, in KiB: under the records of two calls.
pub const SLACK_HEAP_KB: u64 = 512;
const POLL_MS: u64 = 100;

#[derive(Clone, Copy)]
pub struct Mem {
    pub free_frames: u64,
    pub heap_kb: u64,
    pub cpus: u64,
}

/// The figures now, or None if the kernel would not say.
pub fn now() -> Option<Mem> {
    let mut buf = [0u8; size_of::<ProcStatHeader>() + size_of::<ProcStatEntry>()];
    if mk_proc_stat(buf.as_mut_ptr(), 1) < 0 {
        return None;
    }
    let free_kb = field(&buf, offset_of!(ProcStatHeader, mem_free_kb))?;
    let heap_kb = field(&buf, offset_of!(ProcStatHeader, heap_used_kb))?;
    let cpus = field(&buf, offset_of!(ProcStatHeader, cpus_online))? & u64::from(u32::MAX);
    Some(Mem { free_frames: free_kb / 4, heap_kb, cpus })
}

fn field(buf: &[u8], at: usize) -> Option<u64> {
    let bytes = buf.get(at..at.checked_add(8)?)?;
    Some(u64::from_le_bytes(bytes.try_into().ok()?))
}

/// Wait up to `ms` for the free frames to come back within `SLACK_FRAMES`
/// of `before` and the heap within `SLACK_HEAP_KB` of it: the drain zeroes
/// a dying run one unit a tick per CPU. The last reading, whether or not
/// it came back.
pub fn settle(before: Mem, ms: u64) -> Option<Mem> {
    let until = (mk_uptime_ms() as u64).saturating_add(ms);
    loop {
        let m = now()?;
        if back(before, m) || mk_uptime_ms() as u64 >= until {
            return Some(m);
        }
        let _ = mk_idle_ms(POLL_MS);
    }
}

/// Whether `after` is within the slack of `before`, frames and heap.
pub fn back(before: Mem, after: Mem) -> bool {
    lost_frames(before, after) <= SLACK_FRAMES && grown_heap_kb(before, after) <= SLACK_HEAP_KB
}

pub fn lost_frames(before: Mem, after: Mem) -> u64 {
    before.free_frames.saturating_sub(after.free_frames)
}

pub fn grown_heap_kb(before: Mem, after: Mem) -> u64 {
    after.heap_kb.saturating_sub(before.heap_kb)
}

/// Sleep `ms`, so a round lands its kill at a chosen point of a stage.
pub fn pause(ms: u64) {
    if ms > 0 {
        let _ = mk_idle_ms(ms);
    }
}
