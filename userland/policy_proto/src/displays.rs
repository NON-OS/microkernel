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

//! The arrangement of the displays, and the scale and accessibility of each:
//! the values their fields may hold, which are those the compositor takes.

use super::display_access::{DisplayAccess, ACCESS_FIELDS};
use super::field::Field;

/// The scales, in quarters: 1, 1.25, 1.5, 2, 3 and 4 times. 0 leaves the
/// scale to the rule of the panel, and is the default.
pub const SCALES: [u8; 7] = [0, 4, 5, 6, 8, 12, 16];

/// The scale fields, first display first.
pub const SCALE_FIELDS: [Field; 4] =
    [Field::DisplayScale1, Field::DisplayScale2, Field::DisplayScale3, Field::DisplayScale4];

/// Whether `field` may hold `v`: always for a field of another kind.
pub fn may_hold(field: Field, v: u8) -> bool {
    match field {
        Field::DisplayLayout => v <= 1,
        f if SCALE_FIELDS.contains(&f) => SCALES.contains(&v),
        f if ACCESS_FIELDS.contains(&f) => DisplayAccess::unpack(v).is_some(),
        _ => true,
    }
}
