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

//! The one backup job, on a worker thread above a guard page (libc's
//! WorkerSeat), and what it came to. The state is published with Release
//! after the result is written and read with Acquire before it is read, so
//! a result is never read half-written; only the program that started the
//! job is answered with it. A finished job whose program ended, or that
//! was not taken in KEPT_MS, is dropped and wiped before the next request,
//! so a restarted wallet can start its backup.

use alloc::boxed::Box;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicI64, AtomicU32, Ordering};

use nonos_backup::job::{left, run as work, Done, Job};
use nonos_libc::thread::WorkerSeat;
use nonos_libc::{mk_pid_alive, mk_uptime_ms};

use crate::protocol::{EBUSY, ENODEV};

const IDLE: u32 = 0;
const RUNNING: u32 = 1;
const DONE: u32 = 2;

struct Slot {
    state: AtomicU32,
    owner: AtomicU32,
    /// When the worker finished (uptime ms), written before DONE.
    finished: AtomicI64,
    result: UnsafeCell<Option<Done>>,
}

// SAFETY: the worker writes `result` only while the state is RUNNING and
// before its Release store of DONE; the serving thread reads and clears it
// only after an Acquire load sees DONE, then stores IDLE. They never touch
// it at once.
unsafe impl Sync for Slot {}

static SLOT: Slot = Slot {
    state: AtomicU32::new(IDLE),
    owner: AtomicU32::new(0),
    finished: AtomicI64::new(0),
    result: UnsafeCell::new(None),
};
static SEAT: WorkerSeat = WorkerSeat::new();

pub enum Poll {
    None,
    Running,
    /// Another program's job: not this caller's to read.
    Another,
    Done(Done),
}

/// Serving thread: run `job` for `owner`, unless a job is already here.
pub fn start(job: Job, owner: u32) -> Result<(), i32> {
    reap();
    if SLOT.state.compare_exchange(IDLE, RUNNING, Ordering::AcqRel, Ordering::Acquire).is_err() {
        return Err(EBUSY);
    }
    SLOT.owner.store(owner, Ordering::Release);
    let arg = Box::into_raw(Box::new(job)) as usize;
    SEAT.spawn(run, arg).map(|_| ()).map_err(|_| {
        // SAFETY: no thread started, so the box is still this thread's; its
        // drop wipes the words and the password.
        drop(unsafe { Box::from_raw(arg as *mut Job) });
        SLOT.state.store(IDLE, Ordering::Release);
        ENODEV
    })
}

fn run(arg: usize) {
    // SAFETY: `start` handed this thread the box and kept no copy of it.
    let job = unsafe { Box::from_raw(arg as *mut Job) };
    let done = work(*job, nonos_backup::PARAMS, &mut || {});
    // SAFETY: the state is RUNNING, so the serving thread does not read the
    // result; this worker writes it once, then publishes DONE.
    unsafe { *SLOT.result.get() = Some(done) };
    SLOT.finished.store(mk_uptime_ms(), Ordering::Relaxed);
    SLOT.state.store(DONE, Ordering::Release);
}

/// Serving thread: drop and wipe a finished job its owner will not take.
fn reap() {
    if SLOT.state.load(Ordering::Acquire) != DONE {
        return;
    }
    let owner = SLOT.owner.load(Ordering::Acquire);
    let finished = SLOT.finished.load(Ordering::Relaxed);
    if !left(finished, mk_uptime_ms(), mk_pid_alive(owner)) {
        return;
    }
    // SAFETY: DONE was seen with Acquire after the worker's last write, and
    // only this serving thread reads or clears the result.
    if let Some(Done::File(mut file)) = unsafe { (*SLOT.result.get()).take() } {
        crate::wipe::wipe(&mut file);
    }
    SLOT.state.store(IDLE, Ordering::Release);
}

/// Serving thread: what `owner`'s job came to, taken once.
pub fn poll(owner: u32) -> Poll {
    reap();
    let state = SLOT.state.load(Ordering::Acquire);
    if state == IDLE {
        return Poll::None;
    }
    if SLOT.owner.load(Ordering::Acquire) != owner {
        return Poll::Another;
    }
    if state == RUNNING {
        return Poll::Running;
    }
    // SAFETY: DONE was seen with Acquire after the worker's last write.
    let done = unsafe { (*SLOT.result.get()).take() };
    SLOT.state.store(IDLE, Ordering::Release);
    done.map_or(Poll::None, Poll::Done)
}
