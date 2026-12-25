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

//! The battery saving rows of Wi-Fi and Bluetooth read On exactly when the
//! drivers save: a reading off the charger under 20%. Charging, plugged in,
//! no battery, a charge not read, and 20% itself read Off, with when it
//! turns on.

use crate::settings::schema::rows::Tone;
use crate::settings::state::power::{battery, Battery};
use crate::settings::state::power_radio::{bt_saving, saving, wifi_saving, SAVING_OFF};

const PRESENT: i64 = 1 << 8;
const CHARGING: i64 = 1 << 9;
const AC_ONLINE: i64 = 1 << 11;
const AC_KNOWN: i64 = 1 << 12;

#[test]
fn the_rows_read_on_exactly_when_the_drivers_save() {
    let words = [
        PRESENT | 19,
        PRESENT | AC_KNOWN | 5,
        PRESENT | 20,
        PRESENT | CHARGING | 5,
        PRESENT | AC_KNOWN | AC_ONLINE | 5,
        PRESENT | 0xFF,
        5,
        -19,
        -5,
    ];
    for w in words {
        let b = battery(w);
        assert_eq!(saving(b), nonos_libc_rule::battery_low(w), "word {w:#x}: {b:?}");
    }
}

/// The words' numbers are the drivers': 20% and five minutes.
#[test]
fn the_words_say_the_drivers_numbers() {
    assert_eq!(
        i64::from(crate::settings::state::power_radio::LOW_PERCENT),
        nonos_libc_rule::LOW_PERCENT
    );
    assert_eq!(nonos_libc_rule::LOW_BATTERY_REST_MS, 5 * 60_000, "\"every 5 minutes\"");
}

#[test]
fn on_reads_what_each_radio_does_and_off_says_when_it_starts() {
    let low = Battery::Percent(12);
    assert_eq!(wifi_saving(low), ("On: scans every 5 minutes", Tone::Warn));
    assert_eq!(bt_saving(low), ("On: looks for devices less often", Tone::Warn));
    for b in [Battery::Percent(20), Battery::Charging(5), Battery::PluggedIn(5), Battery::None] {
        assert_eq!(wifi_saving(b), (SAVING_OFF, Tone::Idle));
        assert_eq!(bt_saving(b), (SAVING_OFF, Tone::Idle));
    }
}

#[path = "../../../libc/src/battery_low.rs"]
mod nonos_libc_rule;
