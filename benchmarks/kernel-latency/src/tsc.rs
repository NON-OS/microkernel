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
//! The rate of the time stamp counter, measured: the counter read across
//! 200 ms of the monotonic clock. Figures in cycles, seL4's among them,
//! become time at this rate, measured on the machine of the run, never a
//! clock from a data sheet. None where there is no such counter.

use std::time::{Duration, Instant};

#[cfg(target_arch = "x86_64")]
fn counter() -> Option<u64> {
    // SAFETY: RDTSC reads the counter into registers; it touches no memory,
    // and every x86_64 processor has it.
    Some(unsafe { core::arch::x86_64::_rdtsc() })
}

#[cfg(not(target_arch = "x86_64"))]
fn counter() -> Option<u64> {
    None
}

/// Counts a second of the counter, over `window`.
pub fn hz_over(window: Duration) -> Option<u64> {
    let (t0, c0) = (Instant::now(), counter()?);
    std::thread::sleep(window);
    let (c1, ns) = (counter()?, t0.elapsed().as_nanos());
    (c1 > c0 && ns > 0).then(|| (u128::from(c1 - c0) * 1_000_000_000 / ns) as u64)
}

/// The line a run prints for the rate.
pub fn line(hz: Option<u64>) -> String {
    match hz {
        Some(hz) => format!("TSC hz={hz}"),
        None => "TSC none".into(),
    }
}
