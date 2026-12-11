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

//! No time in a report: clock times, dates and boot stamps masked, lines
//! that name uptime, a time zone or a locale dropped.

use crate::scrub_run::run;

#[test]
fn times_and_dates_are_masked_wherever_they_sit() {
    for (line, want) in [
        ("[BRINGUP] t=1234 dev=DRIVER-HDA ev=spawned", "[BRINGUP] <x> dev=DRIVER-HDA ev=spawned"),
        ("at 12:34:56 up", "at <x> up"),
        ("at 9:05:00.", "at <x>."),
        ("built 2026-12-07 here", "built <x> here"),
        ("bios (02/06/2015)", "bios (<x>)"),
        ("glued x2026-12-07y", "glued x<x>y"),
        ("at=5 and 1:23:456", "a<x> and <x>6"),
    ] {
        assert_eq!(run(line).as_deref(), Some(want), "{line}");
    }
    for line in ["at= 5", "12:34 only", "2026-12", "02/06 class", "cut 1/2/15", "[PCI] 00:1f.3"] {
        assert_eq!(run(line).as_deref(), Some(line), "{line}");
    }
}

#[test]
fn a_line_that_names_uptime_a_zone_or_a_locale_is_dropped() {
    for line in ["uptime 3 days", "[TIME] timezone Europe", "TZ=UTC", "locale en_GB"] {
        assert_eq!(run(line), None, "{line}");
    }
}

#[test]
fn report_validation_refuses_unscrubbed_times() {
    use crate::sample::sample;
    use nonos_hwreport::parse::{check, Fault};

    let mut buffer = [0; 4096];
    let (len, _) = sample(&mut buffer);
    let valid = core::str::from_utf8(&buffer[..len]).unwrap();
    assert!(check(valid.as_bytes()).is_ok());
    for text in ["at 12:34:56", "built 2026-12-07", "BIOS 02/06/2015", "t=213", "TZ=UTC"] {
        let report = valid.replace("posture=dma", &format!("{text} posture=dma"));
        assert_eq!(check(report.as_bytes()), Err(Fault::Leak(6)), "{text}");
    }
}
