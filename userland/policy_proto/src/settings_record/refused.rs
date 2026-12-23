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

//! Why a kept settings record is not taken. Either way nothing in it is
//! applied: the answers of setup and the defaults stand, and the boot goes on.

/// The magic without its last byte, which counts the versions from `1`.
const FAMILY: [u8; 3] = *b"NSV";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// A later build wrote it, in a form this one does not know.
    Newer,
    /// Cut short, too long, or not a settings record at all.
    Damaged,
}

impl Refused {
    /// The reason for `raw`, which did not decode.
    pub(crate) fn of(raw: &[u8]) -> Refused {
        match raw.strip_prefix(&FAMILY) {
            Some([b'2'..=b'9', ..]) => Refused::Newer,
            _ => Refused::Damaged,
        }
    }

    /// In words, for the boot log.
    pub fn name(self) -> &'static str {
        match self {
            Refused::Newer => "a later version wrote them",
            Refused::Damaged => "not one whole record",
        }
    }
}
