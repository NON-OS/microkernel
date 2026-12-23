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

//! The Power card of the General page: what this computer offers for
//! power, and what NØNOS does with it, in plain words. The battery is the
//! kernel's reading
//! (`MkBatteryStatus` form 1, from the ACPI capsule's report), read each
//! time the page opens; the rest says what NØNOS does not do, so nobody
//! looks for a switch that is not there. Pure, so the proofs hold it.

use crate::settings::schema::rows::Tone;

/// `MkBatteryStatus` errno for "the firmware declares no battery".
pub const STATUS_NO_BATTERY: i64 = -19;
/// The report word's bits (`power_report.rs`, form 1).
const PRESENT: i64 = 1 << 8;
const CHARGING: i64 = 1 << 9;
const AC_ONLINE: i64 = 1 << 11;
const AC_KNOWN: i64 = 1 << 12;

/// What the kernel said of the battery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Battery {
    /// The page has not asked yet.
    Unasked,
    /// A charge reading, 0..=100.
    Percent(u8),
    /// A charge reading while firmware says it charges.
    Charging(u8),
    /// A charge reading on the charger, firmware saying it does not
    /// charge: a full battery, or one held below full.
    PluggedIn(u8),
    /// The firmware declares no battery.
    None,
    /// A battery, or maybe one, whose charge cannot be read.
    Unreadable,
}

/// The state form's answer: an errno, or the report's word, its charge
/// believed only up to 100.
pub fn battery(rc: i64) -> Battery {
    match (rc, rc & 0xFF) {
        (STATUS_NO_BATTERY, _) => Battery::None,
        (..=-1, _) => Battery::Unreadable,
        (w, _) if w & PRESENT == 0 => Battery::None,
        (_, p) if p > 100 => Battery::Unreadable,
        (w, p) if w & CHARGING != 0 => Battery::Charging(p as u8),
        (w, p) if w & (AC_KNOWN | AC_ONLINE) == AC_KNOWN | AC_ONLINE => Battery::PluggedIn(p as u8),
        (_, p) => Battery::Percent(p as u8),
    }
}

/// The battery row: its charge, if any, and the words around it.
/// At or under this charge, off the charger, the row warns: NONOS
/// does not sleep, so a machine left running empties and stops.
pub const LOW: u8 = 10;

pub fn battery_said(b: Battery) -> (Option<u8>, &'static str, Tone) {
    match b {
        Battery::Unasked => (None, "--", Tone::Idle),
        Battery::Percent(p) if p <= LOW => (Some(p), "%, low: plug in the charger", Tone::Warn),
        Battery::Percent(p) => (Some(p), "%", Tone::Ok),
        // Firmware can keep the charging bit set on a full battery.
        Battery::Charging(100) => (Some(100), "%, full", Tone::Ok),
        Battery::Charging(p) => (Some(p), "%, charging", Tone::Ok),
        Battery::PluggedIn(100) => (Some(100), "%, full", Tone::Ok),
        Battery::PluggedIn(p) => (Some(p), "%, plugged in, not charging", Tone::Ok),
        Battery::None => (None, "No battery", Tone::Idle),
        Battery::Unreadable => (None, "A battery whose charge cannot be read", Tone::Warn),
    }
}

/// The kernel sets no CPU performance state: the processor runs at the
/// speed firmware left it at, and there is no profile to choose.
pub const PROFILE: &str = "None: the CPU runs at the speed firmware sets";
/// NØNOS enters no sleep state; the sleep key and button say so too.
pub const SLEEP: &str = "N\u{d8}NOS does not sleep; it stays on";
/// There is no airplane mode: no one switch turns every radio off. Wi-Fi
/// has its own switch on the Wi-Fi page (it leaves the network and stops
/// scanning and joining); Bluetooth has none, and keeps its passive scan
/// and its bonded devices.
pub const AIRPLANE: &str = "None: Wi-Fi has its own switch; Bluetooth has none";
/// Closing the lid darkens the screen (and locks it, when chosen in
/// Security); the machine runs on.
pub const LID: &str = "Darkens the screen; the machine stays on";
