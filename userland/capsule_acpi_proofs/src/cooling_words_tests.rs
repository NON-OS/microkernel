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

//! The thermal zones and fans in words (boot/cooling_words.rs): a machine
//! with none hears that the firmware lists none, one with some hears how
//! many and what is done with them.

#[path = "../../capsule_acpi/src/boot/cooling_words.rs"]
mod cooling_words;

use cooling_words::{fan_now, fan_told, fans, reached, zones, Words};

/// The sentence as the boot prints it after `[ACPI] `.
fn line(w: Words) -> String {
    let mut s = String::from_utf8(w.head.to_vec()).unwrap();
    if let Some(n) = w.count {
        s.push_str(&n.to_string());
    }
    s.push_str(core::str::from_utf8(w.tail).unwrap());
    s
}

#[test]
fn a_machine_with_neither_hears_the_firmware_lists_none() {
    assert_eq!(line(zones(0)), "No thermal zones: the firmware lists none");
    assert_eq!(line(fans(0, 0)), "No fan control: the firmware lists none");
}

#[test]
fn zones_without_a_fan_say_no_zone_names_one() {
    assert_eq!(line(fans(2, 0)), "No fan control: no thermal zone names a fan");
}

#[test]
fn one_and_many_are_counted_in_words_a_person_reads() {
    assert_eq!(line(zones(1)), "One thermal zone, its temperature read against its trip points");
    assert_eq!(line(zones(3)), "3 thermal zones, each read against its trip points");
    assert_eq!(line(fans(1, 1)), "One fan, turned on and off at its thermal zone's trip points");
    assert_eq!(
        line(fans(2, 4)),
        "4 fans, each turned on and off at its thermal zone's trip points"
    );
}

#[test]
fn every_count_up_to_a_large_machine_has_a_whole_sentence() {
    for z in 0..40 {
        let zl = line(zones(z));
        assert!(zl.contains("thermal zone"), "{zl}");
        for f in 0..40 {
            let fl = line(fans(z, f));
            assert!(fl.contains("fan"), "{fl}");
            assert_eq!(fl.contains(&f.to_string()) || f < 2, true, "{fl}");
        }
    }
}

fn said(passive: bool, hot: bool, critical: bool) -> &'static str {
    core::str::from_utf8(reached(passive, hot, critical)).unwrap()
}

#[test]
fn a_zone_over_its_critical_temperature_is_said_in_plain_words() {
    assert_eq!(said(false, false, true), "A thermal zone is over its critical temperature");
    for (p, h) in [(false, false), (true, false), (false, true), (true, true)] {
        assert_eq!(said(p, h, true), said(false, false, true));
    }
}

#[test]
fn below_critical_the_highest_trip_point_reached_is_said() {
    assert_eq!(said(false, false, false), "No thermal zone has reached a trip point");
    assert_eq!(said(true, true, false), said(false, true, false));
    assert!(said(false, true, false).contains("hot temperature"));
    assert!(said(true, false, false).contains("processors are to slow down"));
    for (p, h) in [(false, false), (true, false), (false, true), (true, true)] {
        assert!(!said(p, h, false).contains("critical temperature"));
    }
}

#[test]
fn a_switched_fan_says_whether_it_runs_and_how_fast() {
    assert_eq!(line(fan_now(true, Some(1800))), " is on, turning at 1800 RPM");
    assert_eq!(line(fan_now(true, None)), " is on; it does not report its speed");
    assert_eq!(line(fan_now(true, Some(0))), " is on, but it reports it is not turning yet");
    for rpm in [None, Some(0), Some(1800)] {
        assert_eq!(line(fan_now(false, rpm)), " is off", "{rpm:?}");
    }
}

#[test]
fn a_fan_that_notifies_says_its_speed_after() {
    assert_eq!(line(fan_told(Some(950))), " reports a change: turning at 950 RPM");
    assert_eq!(line(fan_told(Some(0))), " reports a change: it is not turning");
    assert_eq!(line(fan_told(None)), " reports a change; it does not report its speed");
    for rpm in [None, Some(0), Some(1), Some(u32::MAX - 1)] {
        let s = line(fan_told(rpm));
        assert!(s.starts_with(" reports a change"), "{s}");
        assert_eq!(s.contains("RPM"), rpm.is_some_and(|n| n > 0), "{s}");
    }
}
