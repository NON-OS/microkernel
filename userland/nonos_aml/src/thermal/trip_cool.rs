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
//! _PSV and _AC0 to _AC9 that name no temperature a machine is cooled at:
//! an integer below -50 °C (0 K among them) or above 150 °C. Those trips
//! only slow the processors or start a fan, so one refused is not left
//! unset, which would never cool the zone: the value believed before is
//! kept, and with none a cautious default stands in, so the processors slow
//! and the fans start sooner than any firmware would ask. Our bounds, from
//! no source: no processor or fan is meant to wait past 150 °C. _CRT and
//! _HOT, which end in sleep or power-off, are believed as before; one at a
//! temperature no machine reaches only sets a bit for the log (`ABSURD_CRT`,
//! `ABSURD_HOT`), which changes nothing believed and reads nothing again.

use super::temp::milli_celsius;

/// The hottest a cooling trip is believed at, in m°C.
pub const COOL_HOTTEST_MC: i32 = 150_000;
/// What a refused _PSV with none believed before stands in as, in m°C.
pub const PASSIVE_DEFAULT_MC: i32 = 95_000;
/// What a refused _ACx with none believed before stands in as, in m°C, or
/// the level above it when that is cooler, so the levels still fall.
pub const ACTIVE_DEFAULT_MC: i32 = 60_000;

/// `Trips::faults` bits: the trip answered an integer no machine is cooled at.
pub const REFUSED_PSV: u16 = 1 << 10;
pub const REFUSED_AC: u16 = 1 << 11;
/// `Trips::faults` bits for the log alone: _CRT or _HOT answered an integer
/// below -50 °C or above 150 °C. Not in `UNREAD_TRIPS`.
pub const ABSURD_CRT: u16 = 1 << 12;
pub const ABSURD_HOT: u16 = 1 << 13;

/// Whether `raw`, the integer a cooling trip answered, is refused.
pub fn refused(raw: Option<u64>) -> bool {
    raw.is_some_and(|v| milli_celsius(v).is_none_or(|mc| mc > COOL_HOTTEST_MC))
}
