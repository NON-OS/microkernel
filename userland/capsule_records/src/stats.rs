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

//! The probe arithmetic and its serial lines: percentiles over a sorted
//! sample, a rate from bytes and counter ticks, the random block offsets the
//! storage figure reads at, and the `[RECORD]` line of each figure. Pure, so
//! userland/records_proofs holds it on the host.

use alloc::format;
use alloc::string::String;

pub const MIB: u64 = 1 << 20;

/// Microseconds a second, the scale a spread is printed in.
pub const US: u64 = 1_000_000;

/// The spread of a sample, in the unit it is printed in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spread {
    pub n: usize,
    pub p50: f64,
    pub p99: f64,
    pub max: f64,
}

/// The value at percentile `p` (1 to 100) of `sorted`, by nearest rank: the
/// smallest value with at least `p` per cent of the sample at or below it,
/// so p100 is the largest and no value is ever interpolated. None for an
/// empty sample or a `p` outside 1 to 100.
pub fn percentile(sorted: &[u64], p: u64) -> Option<u64> {
    if sorted.is_empty() || p == 0 || p > 100 {
        return None;
    }
    let rank = (p * sorted.len() as u64).div_ceil(100) as usize;
    Some(sorted[rank - 1])
}

/// `ticks` of a counter running at `hz`, in units of which `per_s` make a
/// second; zero for a counter with no rate.
pub fn scale(ticks: u64, hz: u64, per_s: u64) -> f64 {
    if hz == 0 {
        return 0.0;
    }
    ticks as f64 * per_s as f64 / hz as f64
}

/// The spread of `samples`, sorted in place, in units of which `per_s` make
/// a second. None for an empty sample.
pub fn spread(samples: &mut [u64], hz: u64, per_s: u64) -> Option<Spread> {
    samples.sort_unstable();
    let at = |p| percentile(samples, p).map(|t| scale(t, hz, per_s));
    Some(Spread { n: samples.len(), p50: at(50)?, p99: at(99)?, max: at(100)? })
}

/// MiB a second for `bytes` moved in `ticks` of a counter at `hz`. None when
/// no time passed or the counter has no rate, rather than an infinite rate.
pub fn mib_per_s(bytes: u64, ticks: u64, hz: u64) -> Option<f64> {
    if ticks == 0 || hz == 0 {
        return None;
    }
    Some(bytes as f64 / MIB as f64 * hz as f64 / ticks as f64)
}

/// xorshift64: offsets that do not follow each other, so a read-ahead cannot
/// serve the random-read figure. Zero would stay zero, so it becomes one.
pub fn next_random(state: u64) -> u64 {
    let mut x = if state == 0 { 1 } else { state };
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    x
}

/// A whole block offset in a file of `file` bytes for the random value
/// `r`; zero when the file holds no whole block.
pub fn block_at(r: u64, file: u64, block: u64) -> u64 {
    match file.checked_div(block) {
        Some(blocks) if blocks > 0 => (r % blocks) * block,
        _ => 0,
    }
}

/// The line of a rate: `n` is the bytes moved.
pub fn rate_line(name: &str, mib_s: f64, bytes: u64) -> String {
    format!("[RECORD] {name} {mib_s:.1} MiB/s n={bytes}")
}

/// The line of a spread: the figure is its p50.
pub fn spread_line(name: &str, unit: &str, s: &Spread) -> String {
    format!(
        "[RECORD] {name} {:.3} {unit} n={} p50={:.3} p99={:.3} max={:.3}",
        s.p50, s.n, s.p50, s.p99, s.max
    )
}

/// A figure not taken, and why.
pub fn skipped_line(name: &str, why: &str) -> String {
    format!("[RECORD] {name} skipped {why}")
}

/// The last line, which the host tool reads up to.
pub const DONE: &str = "[RECORD] done";
