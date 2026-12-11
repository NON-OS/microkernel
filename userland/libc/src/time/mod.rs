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

pub mod clock_page;
mod clock_page_read;
mod deadline;
mod rtc;
mod uptime;
mod wall;

pub use clock_page_read::{counter_hz, counter_now, counter_ns};
pub use deadline::Deadline;
pub use rtc::{mk_time_rtc, time_rtc, time_rtc_into, RtcTime};
pub use uptime::mk_uptime_ms;
pub use wall::{mk_time_adjust, mk_time_millis};
