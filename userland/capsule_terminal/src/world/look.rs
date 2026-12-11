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

//! The look of the street: graded in the glacier theme of the City by default, ice
//! light on black with refusals and warnings in their own colour, or the
//! the neon colours of street, which the user picks from the palette.

use nonos_toolkit::design::city_theme::{CityTheme, GLACIER};

use super::World;

/// The theme the street is graded in: glacier, or none when `plain`.
pub fn grade(plain: bool) -> Option<&'static CityTheme> {
    if plain {
        None
    } else {
        Some(&GLACIER)
    }
}

impl World {
    /// Step to the other look; true when the street now shows its own colours.
    pub fn flip_look(&mut self) -> bool {
        self.grade = grade(self.grade.is_some());
        self.grade.is_none()
    }

    /// `rgb` as the street is graded now, as opaque ARGB.
    pub(super) fn ink(&self, rgb: [u8; 3]) -> u32 {
        let px = u32::from_be_bytes([0, rgb[0], rgb[1], rgb[2]]);
        0xff00_0000 | self.grade.map_or(px, |t| t.ink(px))
    }
}
