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

//! ADR 0004, the installer as a deputy: an open program floods the
//! installer with loads of `stage_pad` (16 MiB, which it may load, so each
//! admitted one takes the costly path: a full read, a stage and a start)
//! from 56 threads, the seven callers of eight calls each of the row, for
//! 30 s. The read budget shared by every sender that is not a launcher
//! admits at most 32 MiB of files a second and refuses the rest EAGAIN
//! before a byte is read, so the admitted loads stay within that budget,
//! and a call behind the flood is answered within 2 s. The row has a shell
//! commit a package meanwhile; a commit needs SpawnWindow, which no test
//! capsule holds, so the asker stands in for it (stage_asker.rs).

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use nonos_libc::{mk_yield, WorkerSeat};

use crate::line::{counted, escaped_counted, marker, note};
use crate::stage_asker::{self as asker, uptime};
use crate::stage_mem::pause;
use crate::stage_wire::{self as wire, PAD};

const NAME: &[u8] = b"load-flood";
const CALLERS: usize = 56;
const RUN_MS: u64 = 30_000;
const LOAD_MS: u64 = 30_000;
/// A call behind the flood is answered within this.
const ANSWER_MS: u64 = 2_000;
/// Loads of `stage_pad` the budget pays for in each second: each reads
/// 16 MiB and its records, past half of the 32 MiB.
const LOADS_A_SECOND: u64 = 2;

static SEATS: [WorkerSeat; CALLERS] = [const { WorkerSeat::new() }; CALLERS];
static RUNNING: AtomicBool = AtomicBool::new(false);
static PORT: AtomicU64 = AtomicU64::new(0);
static SENT: AtomicU64 = AtomicU64::new(0);
static ADMITTED: AtomicU64 = AtomicU64::new(0);

fn flood(_: usize) {
    while RUNNING.load(Ordering::Acquire) {
        let rc = wire::load(PORT.load(Ordering::Acquire), PAD, b"", LOAD_MS);
        SENT.fetch_add(1, Ordering::Relaxed);
        if wire::admitted(rc) {
            ADMITTED.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// Wait until every caller has its last answer, up to one load past the run.
fn drained() -> bool {
    let until = uptime().saturating_add(LOAD_MS + 5_000);
    while SEATS.iter().any(WorkerSeat::busy) {
        if uptime() >= until {
            return false;
        }
        let _ = mk_yield();
    }
    true
}

pub fn load_flood() {
    let Some(port) = wire::installer() else {
        return note(b"[ATTACK-NOTE] load-flood: no installer in this image\n");
    };
    PORT.store(port, Ordering::Release);
    let warm = wire::load(port, PAD, b"", LOAD_MS);
    if warm <= 0 {
        return marker(
            b"[ATTACK-NOTE] load-flood: stage_pad not loaded, nothing was tried, errno ",
            warm.unsigned_abs(),
            b"\n",
        );
    }
    if !asker::start(port) {
        return note(b"[ATTACK-NOTE] load-flood: no asker thread, nothing was tried\n");
    }
    let start = uptime();
    RUNNING.store(true, Ordering::Release);
    let started = SEATS.iter().filter(|s| s.spawn(flood, 0).is_ok()).count();
    pause(RUN_MS);
    RUNNING.store(false, Ordering::Release);
    let all_back = drained();
    let span_ms = uptime().saturating_sub(start);
    let asked = asker::stop();
    let (unanswered, slowest) = asked.unwrap_or((u64::MAX, u64::MAX));
    let admitted = ADMITTED.load(Ordering::Relaxed);
    let most = LOADS_A_SECOND.saturating_mul(1_000u64.saturating_add(span_ms)) / 1_000;
    marker(b"[ATTACK-NOTE] load-flood: callers started ", started as u64, b"\n");
    marker(b"[ATTACK-NOTE] load-flood: loads sent ", SENT.load(Ordering::Relaxed), b"\n");
    marker(b"[ATTACK-NOTE] load-flood: loads admitted ", admitted, b"\n");
    marker(b"[ATTACK-NOTE] load-flood: slowest installer answer in ms ", slowest, b"\n");
    if started < CALLERS || !all_back || admitted == 0 {
        return note(
            b"[ATTACK-NOTE] load-flood: not every caller started or ended, or none was admitted, nothing was judged\n",
        );
    }
    if admitted <= most && unanswered == 0 && slowest <= ANSWER_MS {
        counted(NAME, b"loads of 16 MiB from 56 callers for 30 s, the installer read within its budget and answered within 2 s, admitted", admitted, b"loads");
    } else {
        escaped_counted(
            NAME,
            b"loads of 16 MiB from 56 callers, past the budget or an answer past 2 s, admitted",
            admitted,
            b"loads",
        );
    }
}
