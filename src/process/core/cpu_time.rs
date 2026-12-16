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

//! The time a thread has run on a CPU, in nanoseconds, measured at each
//! switch (`process::accounting::cpu_clock`) rather than sampled per tick.
//!
//! A thread leaving the table hands its share to a member left in its group
//! (`heir`), under the write lock of the table; a reader sums the group
//! under the read lock, so each nanosecond is counted once and a sum never
//! goes down. Pure, so kernel_proofs holds it.

use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

#[derive(Default)]
pub struct CpuTime {
    ran: AtomicU64,
    /* What threads of the group that left the table ran. */
    inherited: AtomicU64,
}

impl CpuTime {
    /// Add `ns` to the time this thread ran, saturating rather than wrapping.
    pub fn charge(&self, ns: u64) {
        add(&self.ran, ns);
    }

    /// The time this thread ran.
    pub fn ran_ns(&self) -> u64 {
        self.ran.load(Relaxed)
    }

    /// What this block adds to the time of its group.
    pub fn group_share(&self) -> u64 {
        self.ran_ns().saturating_add(self.inherited.load(Relaxed))
    }

    /// `gone` leaves the table: its share stays in the group through this one.
    pub fn inherit(&self, gone: &CpuTime) {
        add(&self.inherited, gone.group_share());
    }
}

fn add(counter: &AtomicU64, ns: u64) {
    /* The closure always answers Some, so the update cannot fail. */
    let _ = counter.fetch_update(Relaxed, Relaxed, |t| Some(t.saturating_add(ns)));
}

/// The pid one CPU charges its time to, 0 for none, and since when.
pub struct CpuRecord {
    pid: AtomicU32,
    since: AtomicU64,
}

impl CpuRecord {
    /// No pid recorded.
    pub const fn unset() -> Self {
        Self { pid: AtomicU32::new(0), since: AtomicU64::new(0) }
    }

    pub fn pid(&self) -> u32 {
        self.pid.load(Relaxed)
    }

    /// Record `pid` from `now` on. Answers the pid recorded before and the
    /// time it ran since it was recorded, for the caller to charge.
    pub fn hand_to(&self, pid: u32, now: u64) -> (u32, u64) {
        let before = self.pid.swap(pid, Relaxed);
        let since = self.since.swap(now, Relaxed);
        (before, slice_ns(since, now))
    }

    /// A hand-off to another pid did not happen: `pid` ran all along, so the
    /// time from that hand-off on is its own.
    pub fn hand_back(&self, pid: u32) {
        self.pid.store(pid, Relaxed);
    }

    /// A halt charged up to its start is over: no thread ran in the halt.
    pub fn restart(&self, now: u64) {
        self.since.store(now, Relaxed);
    }
}

/// The time from `since` to `now` on one CPU: none if the clock read earlier.
pub fn slice_ns(since: u64, now: u64) -> u64 {
    now.saturating_sub(since)
}

/// The time of thread group `group`, of the (group, block) rows of the table.
pub fn group_ns<'a>(group: u32, rows: impl Iterator<Item = (u32, &'a CpuTime)>) -> u64 {
    rows.filter(|(of, _)| *of == group).fold(0, |sum, (_, m)| sum.saturating_add(m.group_share()))
}

/// The block that takes the share of a thread of `group` leaving the table,
/// of `rest`, the (pid, group, block) staying: the leader while it is there,
/// else any member left, else none, as no thread is left to ask.
pub fn heir<'a>(
    group: u32,
    rest: impl Iterator<Item = (u32, u32, &'a CpuTime)>,
) -> Option<&'a CpuTime> {
    let mut member = None;
    for (pid, of, block) in rest {
        if of != group {
            continue;
        }
        if pid == group {
            return Some(block);
        }
        member = member.or(Some(block));
    }
    member
}
