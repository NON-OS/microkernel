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

//! Events at the rate a broken firmware raises them: the storm bound turns a
//! source that fires past it off, and one under it runs for as long as it
//! likes, but the log a person reads gets one line per kind and source a
//! minute, and the next line says how many were held. A source never seen is
//! said at once, kinds are apart, and a firmware that names new sources
//! without end still has bounded keys and lines.

use crate::quota::{Kind, Quota, KEYS, QUIET_MS};
use nonos_aml::events::{Storms, RUNS, WINDOW_MS};

/// `per_second` events of one source for `seconds`, each counted by the
/// storm bound and, while the source is on, its line asked of the quota.
/// The lines said and the events held, and whether the bound turned it off.
fn storm(q: &mut Quota, kind: Kind, per_second: u64, seconds: u64) -> (u64, u64, bool) {
    let mut storms = Storms::default();
    let (mut said, mut held) = (0, 0);
    for i in 0..per_second * seconds {
        let now = i * 1000 / per_second;
        if storms.hit(0x42, now) {
            return (said, held, true);
        }
        match q.say(kind, 0x42, now) {
            Some(h) => {
                said += 1;
                held += h;
            }
            None => {}
        }
    }
    (said, held, false)
}

#[test]
fn a_query_storm_under_the_bound_says_one_line_a_minute() {
    let mut q = Quota::default();
    let per_second = u64::from(RUNS) * 3 / 4;
    let (said, held, off) = storm(&mut q, Kind::EcNoMethod, per_second, 600);
    assert!(!off, "under the bound it runs on");
    assert_eq!(said, 600_000 / QUIET_MS, "one line a minute for ten minutes");
    assert!(held > 0 && said + held <= per_second * 600, "{said} said, {held} held");
}

#[test]
fn a_storm_past_the_bound_is_turned_off_with_one_line() {
    let mut q = Quota::default();
    let (said, _, off) = storm(&mut q, Kind::EcFaulted, u64::from(RUNS) * 10, 600);
    assert!(off, "past the bound the source is turned off");
    assert_eq!(said, 1, "and its line said once before it was");
    assert!(WINDOW_MS <= QUIET_MS, "turned off inside its first minute");
}

#[test]
fn a_new_source_or_kind_is_said_at_once() {
    let mut q = Quota::default();
    assert_eq!(q.say(Kind::GpeCut, 0x16, 1_000), Some(0));
    assert_eq!(q.say(Kind::GpeCut, 0x16, 2_000), None);
    assert_eq!(q.say(Kind::GpeCut, 0x17, 2_000), Some(0), "another GPE");
    assert_eq!(q.say(Kind::GpeArmed, 0x16, 2_000), Some(0), "another kind");
    assert_eq!(q.say(Kind::GpeCut, 0x16, 1_000 + QUIET_MS), Some(1), "one held");
}

#[test]
fn endless_new_sources_keep_the_keys_and_lines_bounded() {
    let mut q = Quota::default();
    let mut said = 0;
    for n in 0..100_000u64 {
        if q.say(Kind::NotifyUnserved, n, n / 100).is_some() {
            said += 1;
        }
    }
    let minutes = 100_000 / 100 / QUIET_MS + 1;
    assert!(said <= KEYS as u64 + minutes, "{said} lines");
}

#[test]
fn a_clock_that_reads_earlier_says_again_and_never_sticks() {
    let mut q = Quota::default();
    assert_eq!(q.say(Kind::EcNoMethod, 1, 500_000), Some(0));
    assert_eq!(q.say(Kind::EcNoMethod, 1, 500_001), None);
    assert_eq!(q.say(Kind::EcNoMethod, 1, 10), Some(1), "an earlier clock starts afresh");
    assert_eq!(q.say(Kind::EcNoMethod, 1, 11), None);
}
