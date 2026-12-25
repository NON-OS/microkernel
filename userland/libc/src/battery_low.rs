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

//! When the radios save the battery: a battery present, under
//! `LOW_PERCENT`, neither charging nor on a charger the firmware reports.
//! Then the Wi-Fi background scan rests `LOW_BATTERY_REST_MS` between
//! sweeps and Bluetooth looks for devices with a lower duty cycle. The
//! low-battery shutdown is the power service's, and none of this touches it.
//! Pure, so the proofs mount it.

/// Under this charge, in percent, the radios save the battery.
pub const LOW_PERCENT: i64 = 20;
/// Between two Wi-Fi background sweeps on a low battery.
pub const LOW_BATTERY_REST_MS: u64 = 300_000;

const CHARGE: i64 = 0xFF;
const PRESENT: i64 = 1 << 8;
const CHARGING: i64 = 1 << 9;
const AC_ONLINE: i64 = 1 << 11;
const AC_KNOWN: i64 = 1 << 12;

/// Whether `word`, as `mk_battery_state` returns it, is a low battery. An
/// errno, no battery, a charge not read (0xFF), charging or the charger in
/// all read as not low: the radios save only on a reading that says so.
pub const fn battery_low(word: i64) -> bool {
    if word < 0 || word & PRESENT == 0 || word & CHARGING != 0 {
        return false;
    }
    if word & AC_KNOWN != 0 && word & AC_ONLINE != 0 {
        return false;
    }
    let charge = word & CHARGE;
    charge <= 100 && charge < LOW_PERCENT
}
