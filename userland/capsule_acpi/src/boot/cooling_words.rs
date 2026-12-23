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
//! lists none". Pure: the host proofs mount this file as it is.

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
