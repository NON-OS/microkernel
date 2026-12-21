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

//! The asker the stage tests run beside their loads: a thread that asks
//! the installer for its installed list four times a second, as a person
//! at the shell would launch, and keeps the calls left unanswered and the
//! slowest answer. A launch waits behind the same queue, so an installer
//! held by the loads of a test shows here first.

use core::sync::atomic::{AtomicU64, Ordering};

use nonos_libc::{mk_uptime_ms, mk_yield, WorkerSeat};

use crate::stage_mem::pause;
use crate::stage_wire::list;

const ASK_MS: u64 = 5_000;
const ASK_EVERY_MS: u64 = 250;
const REAP_MS: u64 = 10_000;

static ASKER: WorkerSeat = WorkerSeat::new();
static PORT: AtomicU64 = AtomicU64::new(0);
static RUNNING: AtomicU64 = AtomicU64::new(0);
static UNANSWERED: AtomicU64 = AtomicU64::new(0);
static SLOWEST_MS: AtomicU64 = AtomicU64::new(0);

pub fn uptime() -> u64 {
    mk_uptime_ms() as u64
}

fn ask(_: usize) {
    while RUNNING.load(Ordering::Acquire) == 1 {
        let start = uptime();
        if list(PORT.load(Ordering::Acquire), ASK_MS) <= 0 {
            UNANSWERED.fetch_add(1, Ordering::Relaxed);
        }
        SLOWEST_MS.fetch_max(uptime().saturating_sub(start), Ordering::Relaxed);
        pause(ASK_EVERY_MS);
    }
}

/// Start asking the installer at `port`; false if no thread started.
pub fn start(port: u64) -> bool {
    PORT.store(port, Ordering::Release);
    UNANSWERED.store(0, Ordering::Relaxed);
    SLOWEST_MS.store(0, Ordering::Relaxed);
    RUNNING.store(1, Ordering::Release);
    let started = ASKER.spawn(ask, 0).is_ok();
    if !started {
        RUNNING.store(0, Ordering::Release);
    }
    started
}

/// What the asker saw once it stopped: the calls left unanswered and the
/// slowest answer in ms, or None if it never left its seat.
pub fn stop() -> Option<(u64, u64)> {
    RUNNING.store(0, Ordering::Release);
    reaped(&ASKER).then(|| (UNANSWERED.load(Ordering::Relaxed), SLOWEST_MS.load(Ordering::Relaxed)))
}

/// Wait for the thread on `seat` to leave it, killed or done; false if it
/// was still there after `REAP_MS`.
pub fn reaped(seat: &WorkerSeat) -> bool {
    let until = uptime().saturating_add(REAP_MS);
    while seat.busy() {
        if uptime() >= until {
            return false;
        }
        let _ = mk_yield();
    }
    true
}
