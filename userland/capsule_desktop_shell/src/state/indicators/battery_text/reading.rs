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

//! What the battery syscall's answer says.

/// `MkBatteryStatus` errno for "the firmware declares no battery".
pub const STATUS_NO_BATTERY: i64 = -19;

/// The report word's bits (`power_report.rs`, MkBatteryStatus form 1).
const PRESENT: i64 = 1 << 8;
const CHARGING: i64 = 1 << 9;
const DISCHARGING: i64 = 1 << 10;
const AC_ONLINE: i64 = 1 << 11;
const AC_KNOWN: i64 = 1 << 12;
/// Set when bits 16-31 hold the minutes left.
const MINUTES_KNOWN: i64 = 1 << 13;
/// Bits 16-31 all set with MINUTES_KNOWN clear: one battery moves and its
/// firmware gives a rate, which has not held long enough for a time yet.
const CALCULATING: i64 = 0xFFFF << 16;
const IMPOSSIBLE: i64 = 1 << 14;
const MINUTES_SHIFT: u32 = 16;

/// What the same word says of the charger: plugged in, not, or not known
/// (firmware with no AC device, or an answer that is an errno).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ac {
    Online,
    Offline,
    Unknown,
}

impl Ac {
    pub fn from_state(rc: i64) -> Self {
        match (rc < 0, rc & AC_KNOWN != 0, rc & AC_ONLINE != 0) {
            (true, _, _) | (_, false, _) => Self::Unknown,
            (_, _, true) => Self::Online,
            _ => Self::Offline,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Battery {
    /// A real charge reading, 0..=100.
    Percent(u32),
    /// A real charge reading, and firmware says it is charging.
    Charging(u32),
    /// The machine has no battery.
    None,
    /// There is (or may be) a battery but its charge cannot be read.
    Unavailable,
    /// A battery gave a value no battery has: no charge and no time.
    Impossible,
}

impl Battery {
    /// Decode the state form's answer: an errno as `from_status` reads it,
    /// else the report's word, its charge believed only up to 100.
    pub fn from_state(rc: i64) -> Self {
        match (rc, rc & 0xFF) {
            (..=-1, _) => Self::from_status(rc),
            (w, _) if w & PRESENT == 0 => Self::None,
            (w, _) if w & IMPOSSIBLE != 0 => Self::Impossible,
            (_, p) if p > 100 => Self::Unavailable,
            (w, p) if w & CHARGING != 0 => Self::Charging(p as u32),
            (_, p) => Self::Percent(p as u32),
        }
    }

    /// Decode the syscall's return: 0..=100 is a reading, `-ENODEV` is no
    /// battery, anything else is a battery the kernel cannot read.
    pub fn from_status(rc: i64) -> Self {
        if (0..=100).contains(&rc) {
            Self::Percent(rc as u32)
        } else if rc == STATUS_NO_BATTERY {
            Self::None
        } else {
            Self::Unavailable
        }
    }

    pub fn percent(self) -> Option<u32> {
        match self {
            Self::Percent(p) | Self::Charging(p) => Some(p),
            _ => None,
        }
    }
}

/// What the same word says of the time left: until empty while discharging,
/// until full while charging, each known, still being worked out, or not
/// known; nothing while the battery neither charges nor discharges, or when
/// there is no word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeLeft {
    /// Minutes until empty.
    ToEmpty(u32),
    /// Minutes until full.
    ToFull(u32),
    /// Discharging, and firmware gives no rate.
    EmptyUnknown,
    /// Charging, and firmware gives no rate.
    FullUnknown,
    /// Discharging, the rate not steady long enough for a time yet.
    EmptyCalculating,
    /// Charging, the rate not steady long enough for a time yet.
    FullCalculating,
    /// Neither charging nor discharging, no report, or a value no
    /// battery has.
    Idle,
}

impl TimeLeft {
    pub fn from_state(rc: i64) -> Self {
        if rc < 0 || rc & PRESENT == 0 || rc & IMPOSSIBLE != 0 {
            return Self::Idle;
        }
        let minutes = (rc & MINUTES_KNOWN != 0).then_some(((rc >> MINUTES_SHIFT) & 0xFFFF) as u32);
        let calculating = minutes.is_none() && rc & CALCULATING == CALCULATING;
        match (rc & CHARGING != 0, rc & DISCHARGING != 0, minutes) {
            (true, false, Some(m)) => Self::ToFull(m),
            (true, false, None) if calculating => Self::FullCalculating,
            (true, false, None) => Self::FullUnknown,
            (false, true, Some(m)) => Self::ToEmpty(m),
            (false, true, None) if calculating => Self::EmptyCalculating,
            (false, true, None) => Self::EmptyUnknown,
            _ => Self::Idle,
        }
    }
}
