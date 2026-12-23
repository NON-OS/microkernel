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

//! The host throughput of `nonos_vt`, the emulation core the NONOS terminal
//! draws every tab with: how many bytes of program output a second it turns
//! into a screen, per workload. It times the parser and the screen alone,
//! with no drawing and no pty, so it is the ceiling the terminal adds its
//! paint and its I/O to. The other side of CMP-TRM, other terminals fed the
//! same bytes, is run beside it; this crate also writes those bytes out.

pub mod workload;

use std::time::Instant;

use nonos_vt::limits::DEFAULT_SCROLLBACK;
use nonos_vt::term::Term;

/// The size of each workload, and of each read a pty would deliver.
pub const SIZE: usize = 8 << 20;
pub const CHUNK: usize = 64 << 10;

/// Feed `bytes` to a new terminal of the benchmark size, a chunk at a time,
/// and return it with the seconds it took.
pub fn feed_timed(bytes: &[u8]) -> (Term, f64) {
    let mut t = Term::new(workload::COLS, workload::ROWS, DEFAULT_SCROLLBACK);
    let t0 = Instant::now();
    for c in bytes.chunks(CHUNK) {
        t.feed(c);
    }
    (t, t0.elapsed().as_secs_f64())
}

/// MiB a second over `reps` timed runs after one untimed, ranked by
/// `spread`.
pub fn throughput(bytes: &[u8], reps: usize) -> (f64, f64, f64) {
    feed_timed(bytes);
    spread(
        (0..reps.max(1))
            .map(|_| bytes.len() as f64 / (1 << 20) as f64 / feed_timed(bytes).1)
            .collect(),
    )
}

/// The median of `rates`, by the index rule of the kernel latency figures,
/// and the lowest and highest; `rates` holds at least one.
pub fn spread(mut rates: Vec<f64>) -> (f64, f64, f64) {
    rates.sort_by(f64::total_cmp);
    (rates[rates.len() / 2], rates[0], rates[rates.len() - 1])
}

/// `VT throughput <what>: mib_s=<median> min=<lo> max=<hi> bytes=<n> reps=<r>`.
pub fn line(what: &str, bytes: usize, reps: usize, (mid, lo, hi): (f64, f64, f64)) -> String {
    format!(
        "VT throughput {what}: mib_s={mid:.1} min={lo:.1} max={hi:.1} bytes={bytes} reps={reps}"
    )
}
