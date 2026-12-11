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

#[allow(dead_code)]
#[path = "../../../../src/arch/x86_64/time/rtc/bcd.rs"]
mod bcd;
#[allow(dead_code)]
#[path = "../../../../src/arch/x86_64/time/rtc/calendar.rs"]
mod calendar;
#[allow(dead_code)]
#[path = "../../../../src/arch/x86_64/time/rtc/constants.rs"]
mod constants;
#[allow(unused_imports)]
#[path = "../../../../src/arch/x86_64/time/rtc/conversion.rs"]
mod conversion;
#[allow(dead_code)]
#[path = "../../../../src/arch/x86_64/time/rtc/error.rs"]
mod error;
#[path = "../../../../src/arch/x86_64/time/rtc/unix.rs"]
mod unix;
mod types;
#[cfg(test)]
mod tests;
