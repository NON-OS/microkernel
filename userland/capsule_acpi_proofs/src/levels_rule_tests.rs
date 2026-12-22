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
//! Naming the machine's audio when it cannot play.
//! A battery reading's word to the kernel: low said once each time it
//! starts, critical sent at every reading while it lasts and once as it
//! ends, and the power-off run only as it starts.

use crate::levels_rule::{levels, Levels};

fn l(tell_low: bool, power_off: bool, send_critical: Option<bool>) -> Levels {
    Levels { tell_low, power_off, send_critical }
}

#[test]
fn low_is_told_once_each_time_it_starts() {
    assert_eq!(levels(true, false, false, false), l(true, false, None));
    assert_eq!(levels(true, true, false, false), l(false, false, None), "told already");
    assert_eq!(levels(false, false, false, false), l(false, false, None));
}

#[test]
fn critical_powers_off_as_it_starts_and_is_sent_until_it_ends() {
    assert_eq!(levels(false, false, true, false), l(false, true, Some(true)), "it starts");
    assert_eq!(levels(true, true, true, true), l(false, false, Some(true)), "it lasts");
    assert_eq!(levels(false, false, false, true), l(false, false, Some(false)), "it ends");
}

#[test]
fn a_low_and_critical_battery_is_told_both() {
    assert_eq!(levels(true, false, true, false), l(true, true, Some(true)));
}
