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

//! The kernel timer facade: HPET access, callback timers, init, busy
//! delays, boot time, stats, the `now_ns` clock and TSC conversions,
//! re-exported from its child modules.

mod hpet;
mod hrtimer;
mod init;
mod rate;
mod sleep;
mod state;
mod stats;
mod time;
mod tsc;

pub use hpet::is_valid_hpet_base;
pub use hrtimer::{hrtimer_after_ns, tick};
pub use init::{init, init_boot_time};
pub use sleep::{delay_ms, delay_precise_ns, delay_us};
pub use state::BOOT_TIME;
pub use stats::{get_timer_stats, TimerStats};
pub use time::{is_initialized, now_ms, now_ns};
pub use tsc::{get_tsc_frequency, ns_to_tsc, rdtscp, tsc_rate, tsc_to_ns};
