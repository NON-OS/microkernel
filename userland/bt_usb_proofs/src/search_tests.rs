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

//! With no Bluetooth adapter plugged in, the capsule looks at the ports
//! less and less often, up to once a minute, not every second; an adapter
//! plugged in later is still found within a minute; one lost is looked for
//! again at once. The passes are counted on a simulated clock.

use crate::search::{wait_ms, Search, FIRST_MS, MOST_MS};

/// The passes over the ports in `span_ms` on a machine where an adapter
/// is plugged in at `plug_ms` (never, if `None`), and when it was found.
fn passes(span_ms: u64, plug_ms: Option<u64>) -> (u32, Option<u64>) {
    let mut search = Search::new();
    let (mut now, mut count) = (0u64, 0u32);
    while now <= span_ms {
        count += 1;
        if plug_ms.is_some_and(|p| now >= p) {
            return (count, Some(now));
        }
        now += search.missed();
    }
    (count, None)
}

#[test]
fn an_hour_without_an_adapter_is_a_few_dozen_passes() {
    let (hour, found) = passes(3_600_000, None);
    assert_eq!(found, None);
    assert!(hour <= 70, "{hour} passes in an hour; once a second was 3600");
    let (ten, _) = passes(600_000, None);
    assert!(ten <= 15, "{ten} passes in ten minutes");
}

#[test]
fn the_waits_double_and_stop_at_a_minute() {
    assert_eq!(wait_ms(0), FIRST_MS);
    for m in 0..40 {
        let (a, b) = (wait_ms(m), wait_ms(m + 1));
        assert!(b == MOST_MS || b == 2 * a, "{a} then {b}");
        assert!(b <= MOST_MS);
    }
    assert_eq!(wait_ms(u32::MAX), MOST_MS);
}

#[test]
fn an_adapter_plugged_in_later_is_found_within_a_minute() {
    for plug in [0, 500, 30_000, 300_000, 1_799_999] {
        let (_, found) = passes(3_600_000, Some(plug));
        let at = found.expect("the adapter is found");
        assert!(at >= plug && at - plug <= MOST_MS, "plugged {plug}, found {at}");
    }
}

#[test]
fn a_lost_adapter_is_looked_for_again_at_once() {
    let mut search = Search::new();
    for _ in 0..20 {
        search.missed();
    }
    search.reset();
    assert_eq!(search.missed(), FIRST_MS);
}

/// The loop waits by the search, starts it again on a find, and has no
/// fixed one-second wait left; a bound controller's own loop is untouched.
#[test]
fn the_capsule_loop_waits_by_the_search() {
    let drive = include_str!("../../capsule_driver_bt_usb/src/run/drive.rs");
    assert!(drive.contains("env.desk.wait(search.missed());"));
    assert!(drive.contains("search.reset();"));
    assert!(!drive.contains("SEARCH_MS"));
    assert!(!drive.contains("looking each second"));
    let controller = include_str!("../../capsule_driver_bt_usb/src/run/controller.rs");
    assert!(!controller.contains("search"));
}
