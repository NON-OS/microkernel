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

use crate::syscall::{call_raw, N_MK_TIME_RTC};

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RtcTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub _pad: u8,
}

pub extern "C" fn mk_time_rtc(out: *mut RtcTime) -> i64 {
    // SAFETY: the pointers are those of the caller, passed on as given; this wrapper is
    // not yet unsafe (holes.md H-57). The kernel checks each against this
    // the mappings of the process: a wrong one fails or reaches only this process.
    unsafe { call_raw(N_MK_TIME_RTC, [out as u64, 0, 0, 0, 0, 0]) }
}

// SAFETY: RtcTime is repr(C) of a u16 and u8 fields; every bit pattern of
// its 8 bytes is a value, which is all `Plain` asks.
unsafe impl crate::slice::out::Plain for RtcTime {}

/// The wall clock as the RTC has it, by value.
pub fn time_rtc() -> Result<RtcTime, i64> {
    crate::slice::out::out_value(N_MK_TIME_RTC, [0; 6], 0)
}

/// `time_rtc` into the `out` of the caller: the result of the call.
pub fn time_rtc_into(out: &mut RtcTime) -> i64 {
    crate::slice::out::out_into(N_MK_TIME_RTC, [0; 6], 0, out)
}
