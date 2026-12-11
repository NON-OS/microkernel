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

//! A role line, and the bands the type of the wallet sits in: each its design
//! height at the usual Text size, tall enough for its line at any other.

use nonos_toolkit::ttf::line_height_with;

use super::face::font;
use super::roles::{spec, Role, Spec};
use super::tokens::{BAR_H, STATUS_H, TALL, TIGHT};

pub fn line(role: Role) -> i32 {
    let Spec(face, px, ..) = spec(role);
    font(face).map_or(0, |f| line_height_with(f, px))
}

/// `base`, or one `role` line with `air` around it when that is taller.
pub fn fit(base: u32, role: Role, air: u32) -> u32 {
    base.max(u32::try_from(line(role)).unwrap_or(0).saturating_add(air))
}

/// The bar the back control and the name of the screen sit in.
pub fn bar_h() -> u32 {
    fit(BAR_H, Role::ScreenLabel, TIGHT)
}

/// The status line at the foot of the window.
pub fn status_h() -> u32 {
    fit(STATUS_H, Role::Status, TIGHT)
}

/// One of the foot full-width buttons.
pub fn tall_h() -> u32 {
    fit(TALL, Role::Button, 2 * TIGHT)
}

/// The height of a Shield entry field at the usual size.
const FIELD_H: u32 = 44;
//those of / A Shield chip.
const CHIP_H: u32 = 40;
//those of / A home pill.
const PILL_H: u32 = 36;

/// A Shield entry field, its value in the middle.
pub fn field_h() -> u32 {
    fit(FIELD_H, Role::RowValue, TIGHT)
}

/// A Shield amount chip.
pub fn chip_h() -> u32 {
    fit(CHIP_H, Role::RowValue, TIGHT)
}

/// A pill on the home screen.
pub fn pill_h() -> u32 {
    fit(PILL_H, Role::RowValue, TIGHT)
}
