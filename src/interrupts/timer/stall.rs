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

//! Each CPU stamps its tick here, and on its tick looks at the others: one
//! that has taken none for `STALL_NS` is said once, by the first CPU to see
//! it, with the try-only writer, so a serial lock held by the stalled CPU
//! cannot stop the CPU that says it: a line the lock refused is tried again
//! at the next tick. A CPU that ticks again may be said once more if it
//! stalls again.

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use super::stall_rule::{line, stalled, LINE_MAX};
use crate::smp::MAX_CPUS;

static LAST_NS: [AtomicU64; MAX_CPUS] = [const { AtomicU64::new(0) }; MAX_CPUS];
static SAID: [AtomicBool; MAX_CPUS] = [const { AtomicBool::new(false) }; MAX_CPUS];

/// The tick of this CPU, at `now_ns`; then the others looked at.
pub(super) fn on_tick(now_ns: u64) {
    if !cfg!(feature = "nonos-smp") {
        return;
    }
    let me = crate::smp::cpu_id();
    if me >= MAX_CPUS {
        return;
    }
    LAST_NS[me].store(now_ns, Ordering::Release);
    SAID[me].store(false, Ordering::Release);
    for cpu in 0..crate::smp::cpu_count().min(MAX_CPUS) {
        if cpu == me || !crate::smp::cpu_is_online(cpu) {
            continue;
        }
        let last = LAST_NS[cpu].load(Ordering::Acquire);
        if !stalled(now_ns, last) || SAID[cpu].swap(true, Ordering::AcqRel) {
            continue;
        }
        let idle =
            crate::smp::percpu::get(cpu).is_some_and(|d| d.accounting_idle.load(Ordering::Relaxed));
        let pid = crate::process::scheduler::selection::pid_owned_by(cpu);
        let mut out = [0u8; LINE_MAX];
        let n = line(&mut out, cpu, now_ns - last, idle, pid);
        if !crate::sys::serial::core::try_write_line(&out[..n]) {
            SAID[cpu].store(false, Ordering::Release);
        }
    }
}
