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

//! Each piece the capsule can run that a power-only build (the
//! `release-power-only` feature, the one every image ships) leaves out,
//! since it acts on the machine or the broker beyond what the battery, AC,
//! lid and button path needs; and the one it keeps, the backlight. The
//! README's "Release build" says why for each. Pure, proved in
//! capsule_acpi_proofs. Every build loads the tables, finds the EC,
//! connects the regions with their _REG, runs _INI, enters ACPI mode with
//! the GPEs and SCI, and reads batteries, adapters, lids and buttons.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Pic,         // \_PIC(1): firmware's _PRT choice; nothing uses the routes
    Osc,         // \_SB._OSC and the host bridges' _OSC
    Sleep,       // \_S5 to the kernel's soft-off; PREPARE_SLEEP's \_TTS, \_PTS
    Reserved,    // PNP0C01/PNP0C02 ranges the broker then refuses grants over
    Hidden,      // _PS0 on hidden functions, their probe, D3cold after
    Hotplug,     // ACPI and native hot plug: _DCK, _LCK, _EJ0, departures
    Platform,    // I2C, SD and GPIO hosts published as claimable devices
    BatteryTrip, // _BTP, the battery's trip point written
    PowerOff,    // the capsule's own wiped power-off (button, _CRT, battery)
    FixedButton, // the fixed power button taken from the kernel's poll
    Cooling,     // fans, _SCP, passive limits and the _CRT power-off
    Cpu,         // processor _OSC, _PSS and _CST records for the kernel
    Backlight,   // _BCM and the brightness keys
    HwErrors,    // HEST error blocks read and handed back to firmware
    Ports,       // USB port facts and external-port flags to the broker
    TypeC,       // UCSI: PPM_RESET and the Type-C session
    DevicePower, // D-state moves and runtime wake for drivers
}

/// The parts a power-only build runs all the same: the backlight, its
/// `_BCM` and the brightness keys. Hot plug and runtime wake
/// (`DevicePower`) stay off, and are said to be (`off_words`).
pub const SHIPPED: [Part; 1] = [Part::Backlight];

/// Whether a build runs `part`: a full build all of them, a power-only
/// build those `SHIPPED` alone.
pub const fn runs(power_only: bool, part: Part) -> bool {
    let mut i = 0;
    while i < SHIPPED.len() {
        if SHIPPED[i] as u8 == part as u8 {
            return true;
        }
        i += 1;
    }
    !power_only
}

/// The server ops that act, answered EPERM by a power-only build:
/// PREPARE_SLEEP, DEVICE_POWER, GPIO_EVENT, SET_POWER_CAP. SET_BRIGHTNESS
/// answers, as the backlight runs.
pub const ACTING_OPS: [u8; 4] = [5, 10, 13, 20];

/// DEVICE_POWER: a driver's D-state moves and runtime wake.
const DEVICE_POWER: u8 = 10;

pub fn op_runs(power_only: bool, op: u8) -> bool {
    !power_only || !ACTING_OPS.contains(&op)
}

/// What a build leaves off that a person may ask for, and is told so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Off {
    /// Hot plug: a device check or eject from firmware.
    Hotplug,
    /// Runtime wake: a device's wake Notify, or a driver's DEVICE_POWER.
    Wake,
}

/// A Notify no server took, that a part this build leaves off would have:
/// `hotplug` says the hot-plug server would take it (a check or eject on a
/// device that can come and go); value 2 is a device's wake (ACPI 6.5,
/// 5.6.6).
pub const fn notify_off(power_only: bool, value: u8, hotplug: bool) -> Option<Off> {
    if !runs(power_only, Part::Hotplug) && hotplug {
        Some(Off::Hotplug)
    } else if !runs(power_only, Part::DevicePower) && value == 2 {
        Some(Off::Wake)
    } else {
        None
    }
}

/// An op this build refuses that is a part it leaves off.
pub const fn op_off(power_only: bool, op: u8) -> Option<Off> {
    match (runs(power_only, Part::DevicePower), op) {
        (false, DEVICE_POWER) => Some(Off::Wake),
        _ => None,
    }
}
