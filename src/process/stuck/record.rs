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

//! What each process is doing, kept for the stuck line (look.rs): the system
//! call it is in and since when, its user RIP and RSP at that call or at its
//! last interrupt in user space, and when it last took a message. Atomics
//! only, by pid in a fixed table, so the system call path and the timer
//! trap stamp it without a lock or the heap. A development kernel alone
//! keeps it: the module is built only with `nonos-dev-attest`.

use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};

const SLOTS: usize = 1024;
const NO_CALL: u32 = u32::MAX;

struct Slot {
    pid: AtomicU32,
    call: AtomicU32,
    since_ms: AtomicU64,
    rip: AtomicU64,
    rsp: AtomicU64,
    drained_ms: AtomicU64,
}

static TABLE: [Slot; SLOTS] = [const {
    Slot {
        pid: AtomicU32::new(0),
        call: AtomicU32::new(NO_CALL),
        since_ms: AtomicU64::new(0),
        rip: AtomicU64::new(0),
        rsp: AtomicU64::new(0),
        drained_ms: AtomicU64::new(0),
    }
}; SLOTS];

/// The slot of `pid`, taken over from whatever pid had it before.
fn own(pid: u32) -> &'static Slot {
    let s = &TABLE[pid as usize % SLOTS];
    if s.pid.swap(pid, Ordering::AcqRel) != pid {
        s.call.store(NO_CALL, Ordering::Relaxed);
        s.drained_ms.store(0, Ordering::Relaxed);
    }
    s
}

fn read(pid: u32) -> Option<&'static Slot> {
    let s = &TABLE[pid as usize % SLOTS];
    (pid != 0 && s.pid.load(Ordering::Acquire) == pid).then_some(s)
}

/// `pid` entered system call `nr` from user `rip` and `rsp`.
pub fn enter(pid: u32, nr: u64, rip: u64, rsp: u64) {
    if pid == 0 {
        return;
    }
    let s = own(pid);
    s.since_ms.store(crate::time::timestamp_millis(), Ordering::Relaxed);
    s.rip.store(rip, Ordering::Relaxed);
    s.rsp.store(rsp, Ordering::Relaxed);
    s.call.store(nr as u32, Ordering::Release);
}

/// `pid` is back from its system call.
pub fn leave(pid: u32) {
    if let Some(s) = read(pid) {
        s.call.store(NO_CALL, Ordering::Release);
    }
}

/// A timer interrupt stopped `pid` in user space at `rip`, `rsp`.
pub fn user_tick(pid: u32, rip: u64, rsp: u64) {
    if pid == 0 {
        return;
    }
    let s = own(pid);
    if s.call.load(Ordering::Acquire) == NO_CALL {
        s.rip.store(rip, Ordering::Relaxed);
        s.rsp.store(rsp, Ordering::Relaxed);
    }
}

/// `pid` took a message from an inbox it owns.
pub fn drained(pid: u32) {
    if pid != 0 {
        own(pid).drained_ms.store(crate::time::timestamp_millis().max(1), Ordering::Relaxed);
    }
}

/// The system call `pid` is in and since when (ms).
pub(super) fn call_of(pid: u32) -> Option<(u32, u64)> {
    let s = read(pid)?;
    let nr = s.call.load(Ordering::Acquire);
    (nr != NO_CALL).then(|| (nr, s.since_ms.load(Ordering::Relaxed)))
}

/// Its last user RIP and RSP, if any was kept.
pub(super) fn user_of(pid: u32) -> Option<(u64, u64)> {
    let s = read(pid)?;
    let rip = s.rip.load(Ordering::Relaxed);
    (rip != 0).then(|| (rip, s.rsp.load(Ordering::Relaxed)))
}

/// When `pid` last took a message, if ever.
pub(super) fn drained_at(pid: u32) -> Option<u64> {
    let ms = read(pid)?.drained_ms.load(Ordering::Relaxed);
    (ms != 0).then_some(ms)
}

/// Every pid with a slot, for a look over the threads of one program.
pub(super) fn each_pid(mut f: impl FnMut(u32)) {
    for s in &TABLE {
        let pid = s.pid.load(Ordering::Acquire);
        if pid != 0 {
            f(pid);
        }
    }
}
