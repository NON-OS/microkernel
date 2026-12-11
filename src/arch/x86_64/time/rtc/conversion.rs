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

//! Re-exports RTC conversions: BCD encoding, calendar helpers and Unix
//! timestamp to date and back.

pub use super::bcd::{bcd_to_bin, bin_to_bcd};
pub use super::calendar::{day_name, day_of_week, days_in_month, is_leap_year, month_name};
pub use super::unix::{datetime_to_unix, unix_to_datetime};
