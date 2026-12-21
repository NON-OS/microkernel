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

//! The masked stretches of a staged spawn (ADR 0004, the table of the alloc
//! page, and C3 of the fourth review), each timed on this machine and held
//! to its row: the free count, a record copy, a stage unit (copy and hash
//! 64 KiB), a zero unit through `phys_zero_held` as the books zero one, and
//! in `stage_masked_search.rs` the claim, the free and the longest hold of a
//! search. Each row prints its spread as `[BENCH] ... micro:<name>` and then
//! `[BENCH] stage_masked <name> p99_ns=N bound_us=B PASS` or `FAIL`, which
//! the benchmark lane reads. The p99 of the runs is held to the bound, not
//! the max: interrupts stay live in `measure`, and a host that preempts the
//! guest lands in the max of any run.

use alloc::vec;
use core::hint::black_box;

use crate::crypto::hash::blake3_hash;
use crate::memory::phys::allocator::{
    phys_alloc_contiguous_keeping, phys_free_contiguous_reported, phys_free_zeroed_reported,
    phys_total_free_frames, phys_zero_held, FreeReport,
};
use crate::memory::phys::AllocFlags;
use crate::sys::bench::measure::{measure, report, Sample};
use crate::sys::serial::Line;

const ITERATIONS: u32 = 64;
/// A `SERVE_UNIT` of the stage and of the zeroing (src/smp/serve.rs).
const UNIT: usize = 64 * 1024;
const UNIT_PAGES: usize = UNIT / 4096;
/// The largest record a staged call copies in one piece (`TRAILER_MAX`).
const RECORD: usize = 260 * 1024;

/// Time each stretch of the table and say whether it held its row.
pub(super) fn run() {
    let hz = crate::arch::time_counter_hz();
    let free = measure(ITERATIONS, || {
        black_box(phys_total_free_frames());
    });
    judge(b"stage_free_count", &free, 1, hz);
    // Filled, not zeroed: a zero source is the easy path of some copies.
    let mut src = vec![0u8; RECORD];
    src.iter_mut().enumerate().for_each(|(i, b)| *b = (i % 251) as u8);
    let mut dst = vec![0u8; RECORD];
    let record = measure(ITERATIONS, || dst.copy_from_slice(black_box(&src)));
    judge(b"stage_record_copy", &record, 130, hz);
    let (unit_src, unit_dst) = (&src[..UNIT], &mut dst[..UNIT]);
    let stage = measure(ITERATIONS, || {
        unit_dst.copy_from_slice(black_box(unit_src));
        black_box(blake3_hash(black_box(unit_dst)));
    });
    judge(b"stage_unit", &stage, 96, hz);
    zero_unit(hz);
    super::stage_masked_search::run(hz);
}

/// A unit of a run claimed from the top, zeroed again and again through
/// the allocator, then freed as the books free a run they zeroed.
fn zero_unit(hz: u64) {
    let Ok(at) = phys_alloc_contiguous_keeping(UNIT_PAGES, AllocFlags::HIGH, 0) else {
        return verdict(b"stage_zero_unit", P99, None, 32);
    };
    let mut zeroed = true;
    let zero = measure(ITERATIONS, || zeroed &= phys_zero_held(at, UNIT_PAGES));
    let freed = zeroed && phys_free_zeroed_reported(at, UNIT_PAGES) == FreeReport::Freed;
    if !zeroed {
        // Not zeroed whole: the free that zeroes it first.
        let _ = phys_free_contiguous_reported(at, UNIT_PAGES);
    }
    if freed {
        judge(b"stage_zero_unit", &zero, 32, hz);
    } else {
        verdict(b"stage_zero_unit", P99, None, 32);
    }
}

/// Nanoseconds of `ticks` at `hz`, or None where the rate is unknown.
pub(super) fn nanos(ticks: u64, hz: u64) -> Option<u64> {
    let ns = u128::from(ticks).checked_mul(1_000_000_000)?.checked_div(u128::from(hz))?;
    u64::try_from(ns).ok()
}

/// The label of a figure read from the p99 of a sample.
pub(super) const P99: &[u8] = b"p99_ns";

/// Print `sample` and its verdict against `bound_us`, read from its p99.
pub(super) fn judge(name: &[u8], sample: &Sample, bound_us: u64, hz: u64) {
    report(name, sample);
    verdict(name, P99, nanos(sample.summary.p99, hz), bound_us);
}

/// `[BENCH] stage_masked <name> <label>=N bound_us=B PASS|FAIL`, or
/// `uncalibrated` where the counter rate is unknown: no made up figure.
pub(super) fn verdict(name: &[u8], label: &[u8], ns: Option<u64>, bound_us: u64) {
    let mut l = Line::new();
    l.str(b"[BENCH] stage_masked ").str(name);
    match ns {
        Some(ns) => {
            let held = ns <= bound_us.saturating_mul(1_000);
            l.str(b" ").str(label).str(b"=").dec(ns).str(b" bound_us=").dec(bound_us);
            l.str(if held { b" PASS" } else { b" FAIL" });
        }
        None => {
            l.str(b" uncalibrated");
        }
    }
    l.end();
}
