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

//! What the radios do to save a low battery, in the words of the Wi-Fi and
//! Bluetooth pages. The drivers decide by the same reading
//! (`nonos_libc::battery_low`): under 20%, not charging, not on a charger.

use super::power::Battery;
use crate::settings::schema::rows::Tone;

/// Under this charge the radios save the battery.
pub const LOW_PERCENT: u8 = 20;

/// Said while the battery is not low, on both pages.
pub const SAVING_OFF: &str = "Off until the battery is under 20%";
/// The Wi-Fi page while the battery is low.
pub const WIFI_SAVING: &str = "On: scans every 5 minutes";
/// The Bluetooth page while the battery is low.
pub const BT_SAVING: &str = "On: looks for devices less often";

/// Whether the radios save the battery now: a reading off the charger,
/// under `LOW_PERCENT`.
pub fn saving(b: Battery) -> bool {
    matches!(b, Battery::Percent(p) if p < LOW_PERCENT)
}

/// The Wi-Fi page's battery saving row.
pub fn wifi_saving(b: Battery) -> (&'static str, Tone) {
    if saving(b) {
        (WIFI_SAVING, Tone::Warn)
    } else {
        (SAVING_OFF, Tone::Idle)
    }
}

/// The Bluetooth page's battery saving row. Pairing takes the usual scan.
pub fn bt_saving(b: Battery) -> (&'static str, Tone) {
    if saving(b) {
        (BT_SAVING, Tone::Warn)
    } else {
        (SAVING_OFF, Tone::Idle)
    }
}
