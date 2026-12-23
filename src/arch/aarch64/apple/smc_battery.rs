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

//! The battery and the external power from the keys last read, by the rules
//! of AsahiLinux/linux at 8488d50bbc52, drivers/power/supply/macsmc-power.c,
//! as the word MkBatteryStatus answers from
//! (hardware/broker/acpi/power_report.rs). Linux takes a missing voltage key
//! as "no battery"; here it is "not known", as the M5 may name the key
//! otherwise, and there is no word, because one without the present bit says
//! "no battery". Whether a battery on a charger is charged is not told: the
//! key that says why it is not, CHNC, is eight bytes and does not fit an
//! answer. Pure.

use super::smc_keys::Key;
use super::smc_value::Value;
use crate::hardware::broker::acpi::power_report as word;

/// CH0R: bits 15:0 say why no power is taken in, but for the battery
/// manager being busy, bit 8.
const NO_POWER: u32 = 0xffff & !(1 << 8);
/// An input limit under this many milliamperes charges nothing.
const INPUT_MIN_MA: u16 = 100;

/// The battery word, None while no battery is known of.
pub fn report_word(got: impl Fn(Key) -> Option<Value>) -> Option<u64> {
    got(Key::Voltage)?;
    let percent = match got(Key::Percent) {
        Some(Value::U8(p)) if p <= 100 => u64::from(p),
        _ => word::PERCENT_MASK,
    };
    let external = match got(Key::External) {
        Some(Value::U32(0)) => word::AC_KNOWN,
        Some(Value::U32(_)) => word::AC_KNOWN | word::AC_ONLINE,
        _ => 0,
    };
    let used = if discharging(&got) { word::DISCHARGING } else { 0 };
    Some(word::BATTERY_PRESENT | percent | external | used)
}

/// Whether a key says the machine runs on its battery; each is enough
/// (`macsmc_battery_get_status`).
fn discharging(got: &impl Fn(Key) -> Option<Value>) -> bool {
    matches!(got(Key::NoPower), Some(Value::U32(why)) if why & NO_POWER != 0)
        || got(Key::ChargerPresent) == Some(Value::Flag(false))
        || got(Key::ChargerCapable) == Some(Value::Flag(false))
        || matches!(got(Key::InputLimit), Some(Value::U16(ma)) if ma < INPUT_MIN_MA)
}
