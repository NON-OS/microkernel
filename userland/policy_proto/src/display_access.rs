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
//! The accessibility of one display as the store keeps it: its colour
//! filter, high contrast and magnifier in one byte, so a display is kept
//! whole or not at all. Bits 0 to 2 the filter, 3 the contrast, 4 to 6 the
//! step of the magnifier, 7 what it follows. 0 is all of it off.

use super::field::Field;

/// None, greyscale, and the three for a colour the eye confuses.
pub const FILTERS: u32 = 5;
/// The magnifier in quarters: off, then 1.5, 2, 3, 4, 6 and 8 times.
pub const MAG_STEPS: [u32; 7] = [4, 6, 8, 12, 16, 24, 32];

/// The fields, first display first.
pub const ACCESS_FIELDS: [Field; 4] =
    [Field::DisplayAccess1, Field::DisplayAccess2, Field::DisplayAccess3, Field::DisplayAccess4];

/// The greatest byte a field may hold: the last value of each part.
pub const ACCESS_MAX: u8 = 0b1110_1100;

/// The values as the compositor takes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayAccess {
    pub filter: u32,
    pub contrast: u32,
    pub magnify: u32,
    pub follow: u32,
}

impl DisplayAccess {
    /// The byte kept, or None for a value the compositor would not take.
    pub fn pack(&self) -> Option<u8> {
        let step = MAG_STEPS.iter().position(|&m| m == self.magnify)? as u32;
        let known = self.filter < FILTERS && self.contrast < 2 && self.follow < 2;
        known.then_some((self.filter | self.contrast << 3 | step << 4 | self.follow << 7) as u8)
    }

    /// The values of a kept byte, or None for one no display has.
    pub fn unpack(kept: u8) -> Option<DisplayAccess> {
        let v = u32::from(kept);
        let magnify = *MAG_STEPS.get((v >> 4 & 7) as usize)?;
        let filter = v & 7;
        (filter < FILTERS).then_some(DisplayAccess {
            filter,
            contrast: v >> 3 & 1,
            magnify,
            follow: v >> 7,
        })
    }
}
