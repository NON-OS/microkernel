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

//! The thermal zones and fans the firmware lists, said in words a person
//! reads after the boot's count of them: "No fan control: the firmware
//! lists none"; and the trip points the zones have reached, said after
//! each "thermal hottest" line; and each fan, after it is switched and
//! when it notifies, with the speed its _FST reports. Pure: the host proofs mount this file as it is.

/// A sentence, with the count it carries between its two parts, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Words {
    pub head: &'static [u8],
    pub count: Option<u64>,
    pub tail: &'static [u8],
}

const fn bare(head: &'static [u8]) -> Words {
    Words { head, count: None, tail: b"" }
}

/// The zones, each read against its trip points.
pub(crate) fn zones(n: usize) -> Words {
    match n {
        0 => bare(b"No thermal zones: the firmware lists none"),
        1 => bare(b"One thermal zone, its temperature read against its trip points"),
        n => Words {
            head: b"",
            count: Some(n as u64),
            tail: b" thermal zones, each read against its trip points",
        },
    }
}

/// The fans the zones name, each turned on and off at their trip points.
pub(crate) fn fans(zones: usize, n: usize) -> Words {
    match n {
        0 if zones == 0 => bare(b"No fan control: the firmware lists none"),
        0 => bare(b"No fan control: no thermal zone names a fan"),
        1 => bare(b"One fan, turned on and off at its thermal zone's trip points"),
        n => Words {
            head: b"",
            count: Some(n as u64),
            tail: b" fans, each turned on and off at its thermal zone's trip points",
        },
    }
}

/// The highest trip point any zone has reached, said after the
/// "thermal hottest" line that names it.
pub(crate) fn reached(passive: bool, hot: bool, critical: bool) -> &'static [u8] {
    if critical {
        b"A thermal zone is over its critical temperature"
    } else if hot {
        b"A thermal zone is over its hot temperature, below its critical one"
    } else if passive {
        b"A thermal zone has reached the temperature at which the processors are to slow down"
    } else {
        b"No thermal zone has reached a trip point"
    }
}

/// A fan after the service switched it, said as "Fan <path>" and these
/// words, the speed from its _FST (ACPI 6.5, 11.3.4) when it reports one.
pub(crate) fn fan_now(on: bool, rpm: Option<u32>) -> Words {
    match (on, rpm) {
        (false, _) => bare(b" is off"),
        (true, None) => bare(b" is on; it does not report its speed"),
        (true, Some(0)) => bare(b" is on, but it reports it is not turning yet"),
        (true, Some(n)) => {
            Words { head: b" is on, turning at ", count: Some(u64::from(n)), tail: b" RPM" }
        }
    }
}

/// A fan that notified (Notify 0x80, a change in its state), said with the
/// speed its _FST reports after it.
pub(crate) fn fan_told(rpm: Option<u32>) -> Words {
    match rpm {
        None => bare(b" reports a change; it does not report its speed"),
        Some(0) => bare(b" reports a change: it is not turning"),
        Some(n) => Words {
            head: b" reports a change: turning at ",
            count: Some(u64::from(n)),
            tail: b" RPM",
        },
    }
}
