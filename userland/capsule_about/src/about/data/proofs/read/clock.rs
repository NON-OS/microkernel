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

//! The time of day, and the time since the kernel started.

use alloc::format;
use alloc::string::String;

use nonos_libc::{mk_uptime_ms, time_rtc_into, RtcTime};

use super::super::judge::text::after_boot;

/// The time of day the machine has, or without a clock how long it runs.
pub fn clock() -> String {
    let mut t = RtcTime::default();
    if time_rtc_into(&mut t) == 0 {
        return format!("{:02}:{:02}:{:02}", t.hour, t.minute, t.second);
    }
    uptime().map_or_else(|| String::from("an unknown time"), after_boot)
}

pub fn uptime() -> Option<u64> {
    u64::try_from(mk_uptime_ms()).ok()
}
