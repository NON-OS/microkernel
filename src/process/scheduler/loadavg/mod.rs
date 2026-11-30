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

//! The run-queue load average, sampled from the timer interrupt and read by
//! `MkProcStat`. The fold arithmetic is in `math.rs`.

mod math;

use core::sync::atomic::{AtomicU64, Ordering};

use math::{fold, ONE, WEIGHTS};

const EXTRA_BITS: u32 = 16;

static LOAD_1: AtomicU64 = AtomicU64::new(0);
static LOAD_5: AtomicU64 = AtomicU64::new(0);
static LOAD_15: AtomicU64 = AtomicU64::new(0);

pub fn load_averages_fixed() -> [u64; 3] {
    let half = 1 << (EXTRA_BITS - 1);
    let publish = |a: &AtomicU64| (a.load(Ordering::Relaxed) + half) >> EXTRA_BITS;
    [publish(&LOAD_1), publish(&LOAD_5), publish(&LOAD_15)]
}

pub fn update_load_averages() {
    let now = (super::dispatch::runnable_process_count() as u64 * ONE) << EXTRA_BITS;
    for (avg, w) in [&LOAD_1, &LOAD_5, &LOAD_15].into_iter().zip(WEIGHTS) {
        avg.store(fold(avg.load(Ordering::Relaxed), w, now), Ordering::Relaxed);
    }
}
