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

//! The plain calls: who and when, capabilities, lookups, the display.

use crate::machine::{name_of, procs, MODE, OWN_PID};
use crate::user_mem::{bytes, put};

pub fn mk_getpid() -> u32 {
    OWN_PID
}

std::thread_local! {
    static PASSED_MS: core::cell::Cell<i64> = const { core::cell::Cell::new(0) };
    /// When this thread's clock began to run with the host's, if it does.
    static RUNS_FROM: core::cell::Cell<Option<std::time::Instant>> = const { core::cell::Cell::new(None) };
}

/// Two hours, fourteen minutes and nine seconds into the boot, and whatever a
/// proof let pass since on its own thread, or that passed on the host's
/// clock once a proof asked for it to run.
pub fn mk_uptime_ms() -> i64 {
    let ran = RUNS_FROM.with(|r| r.get()).map_or(0, |at| at.elapsed().as_millis() as i64);
    8_049_000 + PASSED_MS.with(|p| p.get()) + ran
}

/// Let this thread's clock run with the host's from now on, for a proof that
/// times what the Terminal does in a tick by the clock it reads.
pub fn clock_runs() {
    RUNS_FROM.with(|r| r.set(Some(r.get().unwrap_or_else(std::time::Instant::now))));
}

/// Let `ms` pass on this thread's clock, for a proof that waits out a motion
/// (the terminal's door into the console). A still never calls it.
pub fn pass_ms(ms: i64) {
    PASSED_MS.with(|p| p.set(p.get() + ms));
}

/// 24 October 2026, 10:00 UTC.
pub fn mk_time_millis() -> i64 {
    1_792_836_000_000
}

/// Whether the scene keeps what is written; the demo machine does not.
pub fn mk_keeping() -> bool {
    crate::scene::get(|s| s.keeps)
}

/// The boot disk of the demo machine: version 1, kept, no reason, zero.
pub fn mk_boot_disk() -> Result<[u8; 4], i64> {
    Ok([1, 1, 0, 0])
}

/// `mk_keeping`, or `None` from a kernel that does not answer.
pub fn keeping() -> Option<bool> {
    crate::scene::get(|s| s.answers.then_some(s.keeps))
}

/// The process that leads `pid`: itself, unless the scene has it a thread.
pub fn mk_thread_group(pid: u32) -> i64 {
    let leader = |s: &crate::scene::Scene| s.threads.iter().find(|t| t.0 == pid).map(|t| t.1);
    i64::from(crate::scene::get(leader).unwrap_or(pid))
}

pub fn mk_cap_check(pid: u32, mask: u64) -> bool {
    procs().iter().any(|&(p, _, m)| p == pid && m & mask == mask)
}

/// Every process's name is announced, the shown driver's among them.
pub fn mk_service_lookup(name: *const u8, len: usize, port: *mut u32, pid: *mut u32) -> i64 {
    // SAFETY: the caller hands `len` bytes at `name`, as the real call does.
    let name = unsafe { bytes(name as usize, len) };
    let Some((p, _, _)) = procs().into_iter().find(|e| name_of(e.1).as_bytes() == name) else {
        return -2;
    };
    // SAFETY: each out pointer is null or a u32 the caller holds.
    unsafe {
        if !port.is_null() {
            put(port as usize, PORT_BASE + p);
        }
        if !pid.is_null() {
            put(pid as usize, p);
        }
    }
    0
}

/// The port of a process is its pid over this.
const PORT_BASE: u32 = 4000;

/// A service answers what the scene says it does; on the fixed machine none
/// does, so the proof board reads as unknown.
pub fn mk_ipc_call_timeout(
    port: u64,
    ask: *const u8,
    ask_len: usize,
    reply: *mut u8,
    room: usize,
    _: u64,
) -> i64 {
    let of_port = |e: &(u32, &'static str, u64)| u64::from(PORT_BASE + e.0) == port;
    let Some((_, name, _)) = procs().into_iter().find(of_port) else { return -110 };
    // SAFETY: the caller hands `ask_len` bytes at `ask`, as the real call does.
    let ask = unsafe { bytes(ask as usize, ask_len) };
    let answer = crate::scene::get(|s| s.answer);
    let Some(said) = answer(name, ask).filter(|a| a.len() <= room) else { return -110 };
    // SAFETY: the caller hands `room` bytes at `reply`, and `said` fits them.
    unsafe {
        said.iter().enumerate().for_each(|(i, b)| put(reply as usize + i, *b));
    }
    said.len() as i64
}

pub fn nonos_display_dimensions(display: u32, w: *mut u32, h: *mut u32) -> i64 {
    if display != 0 || w.is_null() || h.is_null() {
        return -22;
    }
    let (mw, mh) = MODE.with(|m| m.get());
    // SAFETY: both out pointers were checked non-null and are the caller's.
    unsafe { (put(w as usize, mw), put(h as usize, mh)) };
    0
}
