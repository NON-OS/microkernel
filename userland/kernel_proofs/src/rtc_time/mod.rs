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

/*
 * The CMOS clock date arithmetic and its check, the files of the kernel
 * by path: what an RTC reading of any content becomes (NKA-2026-083).
 */

#[path = "../../../../src/arch/x86_64/time/rtc/bcd.rs"]
mod bcd;
#[path = "../../../../src/arch/x86_64/time/rtc/calendar.rs"]
mod calendar;
#[path = "../../../../src/arch/x86_64/time/rtc/constants.rs"]
mod constants;
#[path = "../../../../src/arch/x86_64/time/rtc/conversion.rs"]
mod conversion;
#[cfg(test)]
mod conversion_tests;
#[path = "../../../../src/arch/x86_64/time/rtc/error.rs"]
mod error;
#[cfg(test)]
mod register_tests;
#[cfg(test)]
mod tests;
mod types;
#[path = "../../../../src/arch/x86_64/time/rtc/unix.rs"]
mod unix;
