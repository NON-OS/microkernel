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
//! The CMOS clock register map, status bits and refusals as the driver
//! reads them by name, and the checks of a time and conversions.

use super::constants::{ports, status_a, status_b, status_c, status_d, Register};
use super::conversion::day_of_week;
use super::error::{RtcError, RtcResult};
use super::types::RtcTime;

#[test]
fn the_register_map_and_status_bits_are_the_mc146818s() {
    assert_eq!((ports::CMOS_ADDR, ports::CMOS_DATA), (0x70, 0x71));
    let map = [
        (Register::Seconds, 0x00),
        (Register::SecondsAlarm, 0x01),
        (Register::Minutes, 0x02),
        (Register::MinutesAlarm, 0x03),
        (Register::Hours, 0x04),
        (Register::HoursAlarm, 0x05),
        (Register::DayOfWeek, 0x06),
        (Register::DayOfMonth, 0x07),
        (Register::Month, 0x08),
        (Register::Year, 0x09),
        (Register::StatusA, 0x0A),
        (Register::StatusB, 0x0B),
        (Register::StatusC, 0x0C),
        (Register::StatusD, 0x0D),
        (Register::PostStatus, 0x0E),
        (Register::ShutdownStatus, 0x0F),
        (Register::FloppyTypes, 0x10),
        (Register::HardDiskTypes, 0x12),
        (Register::Equipment, 0x14),
        (Register::BaseMemoryLow, 0x15),
        (Register::BaseMemoryHigh, 0x16),
        (Register::ExtendedMemoryLow, 0x17),
        (Register::ExtendedMemoryHigh, 0x18),
        (Register::ChecksumHigh, 0x2E),
        (Register::ChecksumLow, 0x2F),
        (Register::Century, 0x32),
    ];
    for (r, at) in map {
        assert_eq!(r as u8, at, "{r:?}");
    }
    assert_eq!((status_a::UIP, status_a::RATE_MASK), (0x80, 0x0F));
    let b = [
        status_b::HOUR_24,
        status_b::DM,
        status_b::UIE,
        status_b::AIE,
        status_b::PIE,
        status_b::SET,
    ];
    let c = [status_c::UF, status_c::AF, status_c::PF];
    for bits in [&b[..], &c[..]] {
        let mut seen = 0u8;
        for &x in bits {
            assert!(x.is_power_of_two() && seen & x == 0, "{x:#x}");
            seen |= x;
        }
    }
    assert_eq!(status_d::VRT, 0x80);
}

#[test]
fn every_refusal_says_something_of_its_own() {
    let all = [
        RtcError::NotInitialized,
        RtcError::AlreadyInitialized,
        RtcError::InvalidTime,
        RtcError::InvalidDate,
        RtcError::InvalidAlarm,
        RtcError::UpdateInProgress,
        RtcError::BatteryFailure,
        RtcError::InvalidRegister,
        RtcError::InvalidChecksum,
        RtcError::HardwareError,
        RtcError::Timeout,
        RtcError::NoCenturyRegister,
    ];
    let mut i = 0;
    while i < all.len() {
        assert_eq!(all[i] as usize, i);
        assert!(!all[i].as_str().is_empty());
        assert!(all[..i].iter().all(|e| e.as_str() != all[i].as_str()));
        i += 1;
    }
    let r: RtcResult<()> = Err(RtcError::Timeout);
    assert!(r.is_err());
}

#[test]
fn a_time_validates_converts_and_prints_as_iso_8601() {
    let t = RtcTime::new(2024, 2, 29, 23, 59, 58).with_day_of_week();
    assert!(t.validate().is_ok());
    assert!(t.is_leap_year());
    assert_eq!(t.day_of_year(), 60);
    assert_eq!(t.calculate_day_of_week(), day_of_week(2024, 2, 29));
    assert_eq!(&t.format_iso8601(), b"2024-02-29 23:59:58");
    let back = RtcTime::from_unix_timestamp(t.to_unix_timestamp());
    assert_eq!(
        (back.year, back.month, back.day, back.hour, back.minute, back.second),
        (2024, 2, 29, 23, 59, 58)
    );
    assert!(RtcTime::new(2023, 2, 29, 0, 0, 0).validate().is_err(), "no 29 February in 2023");
    assert!(RtcTime::new(2024, 13, 1, 0, 0, 0).validate().is_err());
    assert!(RtcTime::new(2024, 1, 1, 24, 0, 0).validate().is_err());
}
