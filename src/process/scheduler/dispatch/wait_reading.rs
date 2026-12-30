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

//! The reading of each timed wait: the deadline and CPU it slept with, when
//! the sweep woke it and when it ran again. A wait that ran late is said once
//! on serial, with the time the host held its CPU (`wait_said`), so a late
//! wake is told apart from a busy host.

use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use super::wait_said::{late, line, said, Reading, SAID_LINES};

const SLOTS: usize = 256;
const NONE: u64 = u64::MAX;

struct Slot {
    pid: AtomicU32,
    deadline_ms: AtomicU64,
    woken_ns: AtomicU64,
    cpu: AtomicU32,
    steal_ns: AtomicU64,
}

static TABLE: [Slot; SLOTS] = [const {
    Slot {
        pid: AtomicU32::new(0),
        deadline_ms: AtomicU64::new(0),
        woken_ns: AtomicU64::new(0),
        cpu: AtomicU32::new(0),
        steal_ns: AtomicU64::new(NONE),
    }
}; SLOTS];
static LINES: AtomicU32 = AtomicU32::new(0);

fn slot(pid: u32) -> &'static Slot {
    &TABLE[pid as usize % SLOTS]
}

fn cpu() -> u32 {
    crate::smp::cpu_id() as u32
}

/// The last timed wait of `pid`: its deadline, the CPU it slept on and when
/// the sweep woke it (0: not yet); None when the slot holds another pid.
pub fn reading(pid: u32) -> Option<(u64, u32, u64)> {
    let s = slot(pid);
    if s.pid.load(Ordering::Acquire) != pid {
        return None;
    }
    let got = (
        s.deadline_ms.load(Ordering::Relaxed),
        s.cpu.load(Ordering::Relaxed),
        s.woken_ns.load(Ordering::Relaxed),
    );
    (s.pid.load(Ordering::Acquire) == pid).then_some(got)
}

/// `pid` sleeps until `deadline_ms`, on this CPU.
pub(super) fn slept(pid: u32, deadline_ms: u64) {
    let s = slot(pid);
    let c = cpu();
    s.pid.store(0, Ordering::Release);
    s.deadline_ms.store(deadline_ms, Ordering::Relaxed);
    s.woken_ns.store(0, Ordering::Relaxed);
    s.cpu.store(c, Ordering::Relaxed);
    s.steal_ns.store(crate::arch::steal::stolen_ns(c as usize).unwrap_or(NONE), Ordering::Relaxed);
    s.pid.store(pid, Ordering::Release);
}

/// The sweep woke `pid` at its deadline.
pub(super) fn woken(pid: u32) {
    let s = slot(pid);
    if s.pid.load(Ordering::Acquire) == pid {
        // The first wake is kept: a sweep that retries finds it set.
        let at = crate::time::now_ns().max(1);
        let _ = s.woken_ns.compare_exchange(0, at, Ordering::AcqRel, Ordering::Relaxed);
    }
}

/// The running process is back from a yield: a wait the sweep woke is read,
/// and said when it ran late. Called with interrupts open, as the line takes
/// the serial lock.
pub fn ran_here() {
    if !crate::arch::cpu::interrupts_enabled() {
        return;
    }
    let Some(pid) = crate::process::current_pid() else { return };
    let s = slot(pid);
    if s.pid.load(Ordering::Acquire) != pid {
        return;
    }
    let woken_ns = s.woken_ns.load(Ordering::Acquire);
    if woken_ns == 0 {
        return;
    }
    // Taken once: the slot is cleared before the line, so a yield after it
    // reads nothing.
    if s.pid.compare_exchange(pid, 0, Ordering::AcqRel, Ordering::Relaxed).is_err() {
        return;
    }
    let slept_cpu = s.cpu.load(Ordering::Relaxed);
    let at_sleep = s.steal_ns.load(Ordering::Relaxed);
    let now = crate::arch::steal::stolen_ns(slept_cpu as usize);
    let r = Reading {
        deadline_ms: s.deadline_ms.load(Ordering::Relaxed),
        woken_ns,
        ran_ns: crate::time::now_ns(),
        slept_cpu,
        ran_cpu: cpu(),
        stolen_ns: now.filter(|_| at_sleep != NONE).map(|n| n.saturating_sub(at_sleep)),
    };
    if !said(&late(&r)) || LINES.fetch_add(1, Ordering::Relaxed) >= SAID_LINES {
        return;
    }
    let mut l = crate::sys::serial::Line::new();
    l.str(&line(pid, &r));
    l.end();
}
