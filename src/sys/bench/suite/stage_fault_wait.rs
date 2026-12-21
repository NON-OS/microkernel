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

//! C3 of the fourth review, timed as accepted: the wait of a page fault for
//! the lock of the allocator while one searcher holds the gate, at most
//! 8 x 16 = 128 microseconds. It runs once the other CPUs are up: a second
//! CPU, in a call the boot CPU queues for it, takes the lock the way a fault
//! takes a frame (`phys_allocate_frame`) again and again and keeps its
//! longest wait, while the boot CPU, the one searcher, runs failed searches
//! of a map with no free run through `timed.rs`. That longest wait is held
//! to 128 microseconds, only when every search held the lock at least
//! `YIELD_EVERY` times, so a whole window between two yields was timed: a
//! map of 8 stretches of `SCAN_WORDS` words, a guest of 8 GiB or more.
//! Short of that, or with one CPU online, the row says `uncalibrated`.

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use super::stage_masked::{nanos, verdict};
use super::stage_masked_map::{fragment, give_back, restore, run_frames};
use super::stage_masked_search::RUNS;
use crate::arch::read_time_counter;
use crate::memory::phys::allocator::{
    phys_allocate_frame, phys_claim_timed, phys_deallocate_frame, YIELD_EVERY,
};
use crate::memory::phys::AllocFlags;
use crate::sys::serial::Line;

/// The row of one hold of a search (alloc page), and the bound of the wait:
/// the holds of a searcher between two of its yields, 8 x 16.
const HOLD_US: u64 = 16;
const BOUND_US: u64 = YIELD_EVERY as u64 * HOLD_US;
const _: () = assert!(BOUND_US == 128, "the bound C3 accepted");
/// How long the second CPU takes the lock at most, and the boot CPU waits
/// for it, in seconds of the counter.
const PROBE_S: u64 = 2;

static READY: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);
static DONE: AtomicBool = AtomicBool::new(false);
static LONGEST: AtomicU64 = AtomicU64::new(0);
static TAKES: AtomicU64 = AtomicU64::new(0);
static UNTIL: AtomicU64 = AtomicU64::new(0);

/// On the second CPU, interrupts off as a fault handler runs: take a frame
/// and give it back until told to stop, the take timed.
fn probe(_: usize) {
    READY.store(true, Ordering::Release);
    let until = UNTIL.load(Ordering::Acquire);
    while !STOP.load(Ordering::Acquire) && read_time_counter() < until {
        let start = read_time_counter();
        let frame = phys_allocate_frame(AllocFlags::EMPTY);
        LONGEST.fetch_max(read_time_counter().saturating_sub(start), Ordering::AcqRel);
        TAKES.fetch_add(1, Ordering::AcqRel);
        if let Some(f) = frame {
            let _ = phys_deallocate_frame(f);
        }
    }
    DONE.store(true, Ordering::Release);
}

/// Spin until `flag` is set or the counter passes `until`.
fn wait_for(flag: &AtomicBool, until: u64) -> bool {
    while !flag.load(Ordering::Acquire) {
        if read_time_counter() >= until {
            return false;
        }
        core::hint::spin_loop();
    }
    true
}

/// The first CPU online other than this one.
fn other_cpu() -> Option<usize> {
    let me = crate::smp::cpu_id();
    (0..crate::smp::cpu_count()).find(|&c| c != me && crate::smp::cpu_is_online(c))
}

pub(super) fn run(hz: u64) {
    let Some(cpu) = other_cpu() else {
        return verdict(b"stage_fault_wait", b"max_ns", None, BOUND_US);
    };
    let run = run_frames();
    let kept = fragment(run);
    let until = read_time_counter().saturating_add(hz.saturating_mul(PROBE_S));
    UNTIL.store(until, Ordering::Release);
    let started = crate::smp::ipi::call_on_cpu(cpu, probe, 0).is_ok() && wait_for(&READY, until);
    let (mut found, mut fewest) = (false, u64::MAX);
    for _ in 0..RUNS {
        let (claimed, _, holds) = phys_claim_timed(run);
        fewest = fewest.min(holds);
        if let Ok(addr) = claimed {
            found = true;
            give_back(addr, run);
        }
    }
    STOP.store(true, Ordering::Release);
    let done = started && wait_for(&DONE, until.saturating_add(hz));
    restore(&kept);
    let takes = TAKES.load(Ordering::Acquire);
    let mut l = Line::new();
    l.str(b"[BENCH] stage_masked fault_probe cpu=").dec(cpu as u64).str(b" takes=").dec(takes);
    l.str(b" holds_per_search=").dec(fewest).end();
    // A search that found a run, one that yielded before a whole window, or
    // a probe that never ran beside it, gives no figure.
    let held = done && !found && takes > 0 && fewest >= u64::from(YIELD_EVERY);
    let wait = nanos(LONGEST.load(Ordering::Acquire), hz).filter(|_| held);
    verdict(b"stage_fault_wait", b"max_ns", wait, BOUND_US);
}
