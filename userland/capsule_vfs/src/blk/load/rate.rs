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

//! How fast the boot read of the store went: the bytes the payload reads
//! asked of the disk, how many requests they took, and the milliseconds
//! spent reading, the idle slots between two slices left out. Said once the
//! read is done, so a disk, its driver and its bus can be told apart by speed
//! on the same machine (tools/nonos-disk-rate). Where the cycle counter can
//! be read, each request is timed too, so the line says how long one spent
//! in the kernel and the disk's driver and how long vfs's own work took:
//! the two are told apart when a machine with more CPUs reads slower. Also
//! the line for the kept files the memory free could not hold, which that
//! boot left out.

use alloc::format;
use alloc::string::String;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct ReadRate {
    pub bytes: u64,
    pub requests: u64,
    pub busy_ms: u64,
    /// Nanoseconds the timed requests spent in the store read call, the
    /// kernel and the driver behind it; 0 when none could be timed.
    pub in_call_ns: u64,
    /// The requests timed, and the longest of them.
    pub timed: u64,
    pub longest_ns: u64,
    /// The timed requests that took longer than SLOW_NS.
    pub slow: u64,
}

/// A request longer than this waited for something past the disk: a sleep
/// to the next tick where a wake was missed, or a CPU busy elsewhere.
pub const SLOW_NS: u64 = 500_000;

impl ReadRate {
    /// One request of `bytes` read.
    pub fn read(&mut self, bytes: u64) {
        self.bytes = self.bytes.saturating_add(bytes);
        self.requests = self.requests.saturating_add(1);
    }

    /// One request's time in the store read call, in nanoseconds.
    pub fn timed(&mut self, ns: u64) {
        self.in_call_ns = self.in_call_ns.saturating_add(ns);
        self.timed = self.timed.saturating_add(1);
        self.longest_ns = self.longest_ns.max(ns);
        if ns > SLOW_NS {
            self.slow = self.slow.saturating_add(1);
        }
    }

    /// What the timed requests came to, in microseconds: one request's mean
    /// time in the call, the longest, and the mean time of vfs's own work
    /// a request; None when none was timed.
    pub fn split_us(&self) -> Option<(u64, u64, u64)> {
        if self.timed == 0 {
            return None;
        }
        let call = self.in_call_ns / self.timed / 1000;
        let own = (self.busy_ms.saturating_mul(1_000_000).saturating_sub(self.in_call_ns))
            / self.timed
            / 1000;
        Some((call, self.longest_ns / 1000, own))
    }

    /// Kibibytes a second, over the time spent reading; a read too short to
    /// time is said as no rate at all.
    pub fn kib_per_s(&self) -> Option<u64> {
        if self.busy_ms == 0 {
            return None;
        }
        Some(self.bytes.saturating_mul(1000) / 1024 / self.busy_ms)
    }

    pub fn line(&self) -> String {
        let kib = self.bytes / 1024;
        let split = match self.split_us() {
            Some((call, longest, own)) => format!(
                "; a request {call} us in the kernel and driver (longest {longest} us, {} over \
                 0.5 ms), {own} us in vfs",
                self.slow
            ),
            None => String::new(),
        };
        match self.kib_per_s() {
            Some(rate) => format!(
                "[VFSD] store read at boot: {kib} KiB in {} requests, {} ms reading, {rate} \
                 KiB/s{split}\n",
                self.requests, self.busy_ms
            ),
            None => format!(
                "[VFSD] store read at boot: {kib} KiB in {} requests, too quick to time\n",
                self.requests
            ),
        }
    }
}

/// The line for `n` kept files left out of this boot for want of memory, or
/// none when every file fitted.
pub fn short_line(n: usize) -> Option<String> {
    match n {
        0 => None,
        1 => Some(String::from(
            "[VFSD] 1 kept file left out of this boot: too little memory is free to load it; it \
             stays on the disk, whole\n",
        )),
        n => Some(format!(
            "[VFSD] {n} kept files left out of this boot: too little memory is free to load them; \
             they stay on the disk, whole\n"
        )),
    }
}
