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

//! The time syscalls: millisecond, monotonic and adjusted clock reads, the
//! RTC read with `RtcTimeAbi`, the shared clock page, offset clamping and
//! the CPU time of the caller.

mod cpu_time;
mod cpu_time_rule;
mod offset;
mod read;
mod rtc;

pub use offset::{clamp_ok, compute_offset_ms};
mod clock_page;

pub use clock_page::sys_clock_page;
pub use cpu_time::sys_cpu_time;
pub use read::{sys_time_adjust, sys_time_millis, sys_time_monotonic};
pub use rtc::{sys_time_rtc, RtcTimeAbi};
