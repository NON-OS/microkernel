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
//! The thermal word's report: sent when it changes, once a minute when it
//! does not, at every reading while a zone is critical; said only when the
//! trip points reached change; and the machine powered off once, when a
//! zone first becomes critical.

use crate::cooling::report_rule::{report, Report, RESEND_MS};
use crate::sys::thermal_word::{CRITICAL, HOT, PASSIVE};

const COOL: u64 = 3082; // 35.0 C
const WARM: u64 = 3182;

fn r(send: bool, say: bool, power_off: bool) -> Report {
    Report { send, say, power_off }
}

#[test]
fn the_first_word_is_sent_and_said() {
    assert_eq!(report(None, 0, 0, COOL), r(true, true, false));
}

#[test]
fn an_unchanged_word_waits_a_minute_and_a_changed_one_does_not() {
    let t = 1_000;
    assert_eq!(report(Some(COOL), t, t + RESEND_MS - 1, COOL), r(false, false, false));
    assert_eq!(report(Some(COOL), t, t + RESEND_MS, COOL), r(true, false, false));
    // A new temperature with the same trip points is sent, not said.
    assert_eq!(report(Some(COOL), t, t + 1, WARM), r(true, false, false));
    assert_eq!(RESEND_MS, 60_000);
}

#[test]
fn a_change_in_the_trip_points_reached_is_said() {
    let t = 1_000;
    for (was, now) in
        [(COOL, WARM | PASSIVE), (WARM | PASSIVE, WARM | PASSIVE | HOT), (WARM | HOT, WARM)]
    {
        assert_eq!(report(Some(was), t, t + 1, now), r(true, true, false), "{was:#x} to {now:#x}");
    }
}

#[test]
fn a_critical_zone_powers_off_once_and_is_reported_at_every_reading() {
    let t = 1_000;
    let hot = WARM | CRITICAL;
    assert_eq!(report(None, 0, 0, hot), r(true, true, true), "critical from the first reading");
    assert_eq!(report(Some(WARM), t, t + 1, hot), r(true, true, true));
    assert_eq!(report(Some(hot), t, t + 1, hot), r(true, false, false), "powered off again");
    assert_eq!(report(Some(hot), t, t + 1, WARM), r(true, true, false), "cooled");
}

#[test]
fn the_word_has_the_kernels_layout() {
    use crate::sys::thermal_word::TENTHS_K_MASK;
    assert_eq!((TENTHS_K_MASK, PASSIVE, HOT, CRITICAL), (0xFFFF, 1 << 16, 1 << 17, 1 << 18));
}
