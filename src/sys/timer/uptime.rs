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

//! Uptime and Unix time: milliseconds, microseconds and seconds since boot
//! from the counter, and Unix milliseconds from the boot epoch or the RTC.

#[cfg(all(feature = "nonos-boot-aggregate", not(feature = "nonos-capsule-blobs")))]
use super::tsc::ticks_to_us;
use super::tsc::{rdtsc, ticks_to_ms, BOOT_EPOCH_MS, BOOT_TSC};
use core::sync::atomic::Ordering;

pub fn uptime_ms() -> u64 {
    let boot_tsc = BOOT_TSC.load(Ordering::Relaxed);
    let current_tsc = rdtsc();
    let elapsed_ticks = current_tsc.saturating_sub(boot_tsc);
    ticks_to_ms(elapsed_ticks)
}

/// Read by the boot aggregate's timings (security/boot_aggregate/run.rs).
#[cfg(all(feature = "nonos-boot-aggregate", not(feature = "nonos-capsule-blobs")))]
pub fn uptime_us() -> u64 {
    ticks_to_us(rdtsc().saturating_sub(BOOT_TSC.load(Ordering::Relaxed)))
}

pub fn uptime_seconds() -> u64 {
    uptime_ms() / 1000
}

pub fn unix_timestamp_ms() -> u64 {
    let boot_epoch = BOOT_EPOCH_MS.load(Ordering::Relaxed);
    if boot_epoch == 0 {
        // Get real current time from RTC hardware and convert to milliseconds
        let real_time_seconds = crate::arch::wall_clock::unix_timestamp().unwrap_or(0);
        return (real_time_seconds * 1000) + uptime_ms();
    }
    boot_epoch + uptime_ms()
}

pub fn unix_timestamp() -> u64 {
    unix_timestamp_ms() / 1000
}
