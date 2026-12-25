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

//! Why a scan or a join the panel was asked for will not run. Each of these
//! returned without a word before, so Enter or C on the Wi-Fi page could do
//! nothing and the page looked as if it had not heard.

pub const RADIO_OFF: &str = "Wi-Fi is off; W turns it on";
pub const NO_DRIVER: &str = "No Wi-Fi driver is running";
/// No wireless chip on the bus at all.
pub const NO_HARDWARE: &str = "No Wi-Fi hardware found";
pub const NOT_SCANNED: &str = "Scan first: Enter, then C joins";
/// The computer's own radio switch has the card off (the Intel driver alone
/// reads it). No key on the page turns it on: the switch or its key does.
pub const SWITCH_OFF: &str = "Radio switch off: slide or press it";

/// Why a scan will not run, if it will not: the page's switch first, as W
/// turns it on, then the computer's.
pub fn scan_refusal(radio_on: bool, switch_off: bool) -> Option<&'static str> {
    if !radio_on {
        return Some(RADIO_OFF);
    }
    switch_off.then_some(SWITCH_OFF)
}

/// Why there is nothing to scan with, when no driver answers: no wireless
/// chip on the bus, or one whose driver is not running. Asked after the
/// switches, which say how to turn the radio on, and before any scan, so a
/// machine with no Wi-Fi never shows one it cannot run.
pub fn absent_refusal(driver: bool, adapters: usize) -> Option<&'static str> {
    if driver {
        return None;
    }
    Some(if adapters == 0 { NO_HARDWARE } else { NO_DRIVER })
}

/// Why a join will not run, if it will not: the switches first, then the
/// driver, then whether the highlighted row is one the scan found.
pub fn join_refusal(
    radio_on: bool,
    switch_off: bool,
    driver: bool,
    on_scanned_row: bool,
) -> Option<&'static str> {
    if let Some(why) = scan_refusal(radio_on, switch_off) {
        return Some(why);
    }
    if !driver {
        return Some(NO_DRIVER);
    }
    (!on_scanned_row).then_some(NOT_SCANNED)
}
