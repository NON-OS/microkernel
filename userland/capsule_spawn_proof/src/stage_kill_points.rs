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

//! ADR 0004, round 2 condition 1, for the later record that moves
//! MkProcSpawn into the stage books: a thread of this capsule asks
//! MkProcSpawn to start `stage_pad` from its files and a sibling kills it
//! at one of three points, 100 rounds each: at once (the record copy),
//! within the copy of the image, and after it (where the later record
//! searches and zeroes). Today the call copies to the heap under the hold
//! of its thread, which the teardown gives back. After each set the kernel
//! heap is that of before; on a 4-CPU guest the lane also reads no
//! `DoubleFree` and `lost=0` from the serial log. Free frames are not
//! weighed: a killed thread leaves the stack this capsule mapped for it.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::raw::{call4, Files, MWAT};
use crate::stage_mem::{self as mem, SLACK_HEAP_KB};
use crate::stage_wire::{alive, kill, my_tid, PAD_IMAGE};

const ROUNDS: u64 = 100;
/// Where each set of kills lands: from its first ms, over its span.
const POINTS: [(&str, u64, u64); 3] =
    [("record copy", 0, 1), ("image copy", 2, 40), ("after", 40, 400)];
const STEP_MS: u64 = 7;
/// CoreExec, IPC and Memory: all `stage_pad` needs.
const CAPS: u64 = 0x19;
const WAIT: Duration = Duration::from_secs(10);
const DRAIN: Duration = Duration::from_secs(10);

static TID: AtomicU32 = AtomicU32::new(0);
/// The answer of a call the kill came too late for, 0 while none.
static DONE: AtomicU64 = AtomicU64::new(0);

/// One round: start the call, kill its thread `delay` ms in, wait for it to
/// go, and reap a child a late kill let start.
fn round(files: &Arc<Files>, delay: u64) -> Result<(), String> {
    TID.store(0, Ordering::Release);
    DONE.store(0, Ordering::Release);
    let f = Arc::clone(files);
    std::thread::spawn(move || {
        TID.store(my_tid(), Ordering::Release);
        let rc = f.spawn(CAPS, &[]);
        DONE.store(u64::try_from(rc).unwrap_or(0), Ordering::Release);
    });
    let until = Instant::now() + WAIT;
    while TID.load(Ordering::Acquire) == 0 && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(1));
    }
    let tid = TID.load(Ordering::Acquire);
    std::thread::sleep(Duration::from_millis(delay));
    let _ = kill(tid);
    while tid != 0 && alive(tid) && Instant::now() < until + WAIT {
        std::thread::sleep(Duration::from_millis(1));
    }
    if tid == 0 || alive(tid) {
        return Err(format!("the thread of round {delay} ms did not start or did not end"));
    }
    match DONE.load(Ordering::Acquire) {
        0 => Ok(()),
        pid => {
            let _ = call4(MWAT, pid, 5_000, 0, 0);
            Ok(())
        }
    }
}

pub fn check() -> Result<String, String> {
    let files = Arc::new(Files::read(PAD_IMAGE).map_err(|e| format!("{PAD_IMAGE}: {e}"))?);
    // One whole call first, so what a first call leaves is in the baseline.
    let warm = files.spawn(CAPS, &[]);
    if let Ok(pid) = u64::try_from(warm) {
        let _ = call4(MWAT, pid, 5_000, 0, 0);
    }
    let before = mem::now().ok_or("MkProcStat gave no header")?;
    let mut notes = Vec::new();
    for (name, first, span) in POINTS {
        for r in 0..ROUNDS {
            round(&files, first + r.saturating_mul(STEP_MS) % span)?;
        }
        std::thread::sleep(DRAIN);
        let after = mem::now().ok_or("MkProcStat gave no header")?;
        if mem::grown_heap_kb(before, after) > SLACK_HEAP_KB {
            return Err(format!("after the kills at the {name}: {before:?} then {after:?}"));
        }
        notes.push(name);
    }
    Ok(format!("{ROUNDS} kills at each of {notes:?} on {} CPUs, the heap back", before.cpus))
}
