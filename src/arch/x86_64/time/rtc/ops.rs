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

//! Re-exports RTC time operations: local, raw, checked and Unix reads, and
//! `set_unix_timestamp` and `write_rtc`.

pub use super::read::{
    read_local_time, read_rtc, read_rtc_checked, read_rtc_time, read_unix_timestamp,
};
pub use super::write::{set_unix_timestamp, write_rtc};
