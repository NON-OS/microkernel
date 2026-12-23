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

//! The timer clock reads: `now_ns` converts TSC ticks since boot to
//! nanoseconds (2.5 GHz if uncalibrated), plus `now_ms` and the init
//! query.

use core::sync::atomic::Ordering;

use super::state::{BOOT_TIME, TIMER_INITIALIZED};
use super::tsc::rdtsc;

pub fn now_ns() -> u64 {
    let current_tsc = rdtsc();
    let boot_tsc = BOOT_TIME.load(Ordering::Relaxed);
    super::tsc::tsc_to_ns(current_tsc.saturating_sub(boot_tsc))
}

pub fn is_initialized() -> bool {
    TIMER_INITIALIZED.load(Ordering::Relaxed)
}

pub fn now_ms() -> u64 {
    now_ns() / 1_000_000
}
