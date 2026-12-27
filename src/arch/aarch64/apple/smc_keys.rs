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

//! The SMC keys the kernel reads, as a closed list: battery, charger, lid,
//! power button and temperatures. Only a `Key` can be polled, so no key that sets a charge
//! limit, stops the charge or forces a discharge has a name here, and none
//! can be given as a number. Names and types are those of AsahiLinux/linux at
//! 8488d50bbc52: drivers/power/supply/macsmc-power.c for the battery and
//! charger, drivers/input/misc/macsmc-input.c for the lid and button, and
//! arch/arm64/boot/dts/apple/hwmon-common.dtsi and hwmon-laptop.dtsi for the
//! temperatures, "expected on all systems" and "on all laptops"; the tree of
//! the M5 there (t8142-j813.dts) has no SMC. Each
//! fits the answer itself. Which of them the SMC of the M5 (t8142) holds is
//! not known: one it refuses, or answers in another size, is not known
//! either, and never zero. Pure.

use super::smc_types::key;
use super::smc_value::Kind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// B0AV, millivolts.
    Voltage,
    /// BUIC, percent.
    Percent,
    /// CH0R, why no power is taken in.
    NoPower,
    /// CHCE, a charger is there.
    ChargerPresent,
    /// CHCC, that charger can charge.
    ChargerCapable,
    /// AC-i, the input current limit in milliamperes; firmware of macOS
    /// 15.4 and later has dropped it.
    InputLimit,
    /// CHIS, external power is there when not 0.
    External,
    /// BSFC, the battery is full.
    Full,
    /// CHSC, the battery is being charged.
    Charging,
    /// B0TE and B0TF, the minutes until empty and until full, 0xffff for none.
    TimeToEmpty,
    TimeToFull,
    /// B0AT, the battery, in tenths of a kelvin.
    BatteryHeat,
    /// TB0T, the hottest spot of the battery.
    BatteryHotspot,
    /// TCHP, the charge regulator.
    ChargerHeat,
    /// TW0P, the Wi-Fi and Bluetooth module.
    WirelessHeat,
    /// TH0x, the NAND flash.
    FlashHeat,
    /// MSLD, not 0 when the lid is closed.
    Lid,
    /// bHLD, bit 0 set while the power button is down.
    PowerButton,
}

impl Key {
    /// The name of the key as the SMC takes it.
    pub const fn code(self) -> u32 {
        key(match self {
            Key::Voltage => b"B0AV",
            Key::Percent => b"BUIC",
            Key::NoPower => b"CH0R",
            Key::ChargerPresent => b"CHCE",
            Key::ChargerCapable => b"CHCC",
            Key::InputLimit => b"AC-i",
            Key::External => b"CHIS",
            Key::Full => b"BSFC",
            Key::Charging => b"CHSC",
            Key::TimeToEmpty => b"B0TE",
            Key::TimeToFull => b"B0TF",
            Key::BatteryHeat => b"B0AT",
            Key::BatteryHotspot => b"TB0T",
            Key::ChargerHeat => b"TCHP",
            Key::WirelessHeat => b"TW0P",
            Key::FlashHeat => b"TH0x",
            Key::Lid => b"MSLD",
            Key::PowerButton => b"bHLD",
        })
    }

    /// The type Linux reads the key as, a float as its four bytes (smc_heat.rs).
    pub const fn kind(self) -> Kind {
        match self {
            Key::Percent | Key::Lid => Kind::U8,
            Key::ChargerPresent | Key::ChargerCapable | Key::Full | Key::Charging => Kind::Flag,
            Key::NoPower | Key::External | Key::PowerButton => Kind::U32,
            Key::BatteryHotspot | Key::ChargerHeat | Key::WirelessHeat | Key::FlashHeat => {
                Kind::U32
            }
            Key::Voltage
            | Key::InputLimit
            | Key::TimeToEmpty
            | Key::TimeToFull
            | Key::BatteryHeat => Kind::U16,
        }
    }
}
