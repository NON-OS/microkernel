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

//! Busy-wait delays: `busy_sleep_ns` spins on `now_ns`, and
//! `delay_precise_ns`, `delay_us` and `delay_ms` spin with PAUSE until
//! the TSC reaches the target tick count.

use super::time::now_ns;
use super::tsc::{ns_to_tsc, rdtsc};

pub fn busy_sleep_ns(ns: u64) {
    let start = now_ns();
    while now_ns() - start < ns {
        // SAFETY: PAUSE is a spin-wait hint with no architectural effect.
        unsafe {
            core::arch::asm!("pause");
        }
    }
}

pub fn delay_precise_ns(nanoseconds: u64) {
    let start_tsc = rdtsc();
    let target_ticks = ns_to_tsc(nanoseconds);
    let end_tsc = start_tsc + target_ticks;
    while rdtsc() < end_tsc {
        // SAFETY: PAUSE is a spin-wait hint with no architectural effect.
        unsafe {
            core::arch::asm!("pause");
        }
    }
}

pub fn delay_us(microseconds: u64) {
    delay_precise_ns(microseconds * 1000)
}

pub fn delay_ms(milliseconds: u64) {
    delay_precise_ns(milliseconds * 1_000_000)
}
