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

//! The probe clock and its serial lines.
//!
//! Every figure is timed by the time-stamp counter, read through the clock
//! page (MkClockPage), which gives its rate: the uptime clock counts whole
//! milliseconds, coarser than one loopback round trip.

use alloc::string::String;

use nonos_libc::slice::bytes::debug_line;
use nonos_libc::time::{counter_hz, counter_now};

use crate::stats;

/// The counter and its rate; only made when the page gives both.
#[derive(Clone, Copy)]
pub struct Clock {
    pub hz: u64,
}

impl Clock {
    pub fn new() -> Option<Clock> {
        let hz = counter_hz()?;
        counter_now()?;
        Some(Clock { hz })
    }

    pub fn now(&self) -> u64 {
        counter_now().unwrap_or(0)
    }
}

/// One serial line. MkDebug takes at most 256 bytes, and every line here is
/// far shorter.
pub fn say(line: &str) {
    let mut out = String::from(line);
    out.push('\n');
    let _ = debug_line(out.as_bytes());
}

pub fn rate(name: &str, clock: Clock, bytes: u64, ticks: u64) {
    match stats::mib_per_s(bytes, ticks, clock.hz) {
        Some(v) => say(&stats::rate_line(name, v, bytes)),
        None => skipped(name, "no time passed on the counter"),
    }
}

pub fn spread(name: &str, unit: &str, per_s: u64, clock: Clock, samples: &mut [u64]) {
    match stats::spread(samples, clock.hz, per_s) {
        Some(s) => say(&stats::spread_line(name, unit, &s)),
        None => skipped(name, "no samples"),
    }
}

pub fn skipped(name: &str, why: &str) {
    say(&stats::skipped_line(name, why));
}
