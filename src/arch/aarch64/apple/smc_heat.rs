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

//! The temperatures of the SMC, as the kernel keeps them on every machine: the
//! hottest in the word of hardware/broker/acpi/platform_event.rs. That word
//! can also say a zone is past a mark; from here it never does, because no
//! source gives a temperature at which an M5 must slow or stop, and none has
//! been measured.
//!
//! B0AT is in tenths of a kelvin (macsmc-power.c); the others are read as
//! 32-bit floats of degrees Celsius (drivers/hwmon/macsmc-hwmon.c in
//! AsahiLinux/linux at 8488d50bbc52). That file has the SMC say the type of
//! each, through the shared buffer, which may be out of reach here; a key of the
//! other type, eight bytes, answers in another size, and an integer of four
//! bytes lies outside the numbers believed. Pure.

use super::smc_keys::Key;
use super::smc_value::Value;
use crate::hardware::broker::acpi::platform_event::TENTHS_K_MASK;

/// The keys that give a temperature.
pub const SENSORS: [Key; 5] =
    [Key::BatteryHeat, Key::BatteryHotspot, Key::ChargerHeat, Key::WirelessHeat, Key::FlashHeat];

/// 0 °C in tenths of a kelvin, as Linux and the ACPI capsule round it.
const ZERO_C: u32 = 2732;
/// What is believed, 1 to 150 °C, the bounds of the ACPI capsule
/// (capsule_acpi power/heat.rs); a 0 is not taken for a temperature.
const COLDEST: u32 = 10;
const HOTTEST: u32 = 1500;
/// The same two as floats. The bits of positive floats are in the order of
/// their values, and those of a negative one, an infinity or a NaN are not
/// between these.
const COLDEST_BITS: u32 = 0x3f80_0000;
const HOTTEST_BITS: u32 = 0x4316_0000;

/// What `key` gave, in tenths of a degree Celsius.
pub fn tenths_c(key: Key, got: Option<Value>) -> Option<u32> {
    match (key, got?) {
        (Key::BatteryHeat, Value::U16(k)) => {
            u32::from(k).checked_sub(ZERO_C).filter(|t| (COLDEST..=HOTTEST).contains(t))
        }
        (Key::BatteryHeat, _) => None,
        (_, Value::U32(bits)) if SENSORS.contains(&key) => float_tenths(bits),
        _ => None,
    }
}

/// A float in tenths, cut off, in integers alone: the kernel may not use
/// the FP registers, which hold those of a task.
fn float_tenths(bits: u32) -> Option<u32> {
    if !(COLDEST_BITS..=HOTTEST_BITS).contains(&bits) {
        return None;
    }
    // 1 to 150 has the exponents 0 to 7, stored with 127 added, so the 24-bit
    // significand is shifted by 23 down to 16.
    let significand = (bits & 0x7f_ffff) | (1 << 23);
    Some((significand * 10) >> (127 + 23 - (bits >> 23)))
}

/// The thermal word, with no mark; None while no temperature is known.
pub fn thermal_word(got: impl Fn(Key) -> Option<Value>) -> Option<u64> {
    let hottest = SENSORS.iter().filter_map(|&k| tenths_c(k, got(k))).max()?;
    Some(u64::from(hottest + ZERO_C) & TENTHS_K_MASK)
}
