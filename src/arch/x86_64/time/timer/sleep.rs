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

//! Busy-wait delays: `delay_precise_ns`, `delay_us` and `delay_ms` spin
//! with PAUSE until the TSC reaches the target tick count.

use super::tsc::{ns_to_tsc, rdtsc};

pub fn delay_precise_ns(nanoseconds: u64) {
    let start_tsc = rdtsc();
    let target_ticks = ns_to_tsc(nanoseconds);
    let end_tsc = start_tsc.saturating_add(target_ticks);
    while rdtsc() < end_tsc {
        // SAFETY: PAUSE is a spin-wait hint with no architectural effect.
        unsafe {
            core::arch::asm!("pause");
        }
    }
}

pub fn delay_us(microseconds: u64) {
    delay_precise_ns(microseconds.saturating_mul(1000))
}

pub fn delay_ms(milliseconds: u64) {
    delay_precise_ns(milliseconds.saturating_mul(1_000_000))
}
