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

//! What an entry holds, and whether a STARK proves it.

/// The kind word of an entry. The numbers are the order entries appear in.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Kind {
    /// The anonymous device statement of `nonos-device-attest`.
    Device = 1,
    /// An NPRF v1 isolation container.
    Isolation = 2,
    /// One running capsule v4 trailer.
    Capsule = 3,
}

impl Kind {
    pub fn from_u16(v: u16) -> Option<Kind> {
        match v {
            1 => Some(Kind::Device),
            2 => Some(Kind::Isolation),
            3 => Some(Kind::Capsule),
            _ => None,
        }
    }

    pub fn code(self) -> u16 {
        self as u16
    }

    /// True when the entry is a proof a verifier checks; false when it is
    /// reported, as the capsule set is.
    pub fn proven(self) -> bool {
        !matches!(self, Kind::Capsule)
    }

    /// How many entries of the kind one bundle carries, at least and at most.
    pub fn bounds(self) -> (usize, usize) {
        match self {
            Kind::Device => (1, 1),
            Kind::Isolation => (0, 1),
            Kind::Capsule => (0, crate::MAX_ENTRIES - 2),
        }
    }
}
