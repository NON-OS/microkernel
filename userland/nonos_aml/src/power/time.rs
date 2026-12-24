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

//! The charge, and the time to empty and to full, from _BST's rate and
//! remaining capacity and the battery's last full charge (ACPI 6.5,
//! 10.2.2.11). The rate is in the same unit as the capacities, mA against
//! mAh or mW against mWh, so the ratio is hours whichever the battery
//! reports in.

use super::info::BatteryInfo;
use super::status::BatteryStatus;

/// The capacity a full battery holds: its last full charge, else its design
/// capacity, a zero counting as unknown in either; None when neither is
/// given. The percentage, the time to full and the charge over several
/// batteries all take it, so they agree on which number a battery is held to.
pub fn full(info: &BatteryInfo) -> Option<u32> {
    info.last_full.filter(|f| *f > 0).or(info.design_capacity.filter(|d| *d > 0))
}

/// The battery's full capacity as energy, in mWh, to weigh batteries that
/// report in different units against each other: a capacity in mAh times its
/// design voltage in mV, over 1000; one in mAh with no voltage given stays
/// as it is, the best there is. None as for `full`.
pub fn full_energy(info: &BatteryInfo) -> Option<u64> {
    let f = u64::from(full(info)?);
    match (info.milliamp, info.design_voltage.filter(|v| *v > 0)) {
        (true, Some(mv)) => Some((f * u64::from(mv) / 1000).max(1)),
        _ => Some(f),
    }
}

/// The most a capacity, a remaining charge or a rate can be: a thousand
/// watt-hours, amp-hours, watts or amps. A laptop's battery holds under a
/// hundred watt-hours and draws under a hundred watts; a value past this is
/// one no battery has, such as a rate firmware gives as a negative number.
pub const MOST: u32 = 1_000_000;

fn past_most(v: Option<u32>) -> bool {
    v.is_some_and(|v| v > MOST)
}

/// Whether `info` gives a capacity or a level no battery has.
pub fn impossible_info(info: &BatteryInfo) -> bool {
    [info.design_capacity, info.last_full, info.warning, info.low].into_iter().any(past_most)
}

/// Whether `status` gives a remaining charge or a rate no battery has.
pub fn impossible_status(status: &BatteryStatus) -> bool {
    [status.remaining, status.rate].into_iter().any(past_most)
}

/// Minutes until empty while discharging, until full while charging;
/// None when idle, when the rate or a capacity is unknown or zero, or when
/// either package gives a value no battery has (`MOST`).
pub fn minutes_left(info: &BatteryInfo, status: &BatteryStatus) -> Option<u32> {
    if impossible_info(info) || impossible_status(status) {
        return None;
    }
    let rate = u64::from(status.rate.filter(|r| *r > 0)?);
    let left = u64::from(status.remaining?);
    let amount = if status.discharging {
        left
    } else if status.charging {
        u64::from(full(info)?).saturating_sub(left)
    } else {
        return None;
    };
    u32::try_from(amount * 60 / rate).ok()
}

/// The charge as a percentage of the last full charge (else of the design
/// capacity), 0 to 100; None when either number is unknown or zero.
pub fn percent(info: &BatteryInfo, status: &BatteryStatus) -> Option<u8> {
    let full = full(info)?;
    let left = status.remaining?;
    Some((u64::from(left.min(full)) * 100 / u64::from(full)) as u8)
}
