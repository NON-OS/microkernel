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

//! The types a computed style holds for positioning, floats and grid
//! tracks, with the track limits of a grid template.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Position {
    Static,
    Relative,
    Absolute,
}

/// Whether a box is taken out of the normal flow to one side, with the rest of
/// the content of the block wrapping around it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Float {
    None,
    Left,
    Right,
}

/// Which floats a box drops below before it is laid: `clear`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Clear {
    None,
    Left,
    Right,
    Both,
}

/* One grid track: a length, a percentage of the size of the grid in hundredths
 * of a percent, a fraction of the leftover space in hundredths of an fr,
 * or sized by its items' content (auto, min-content, max-content). Four
 * bytes, so the column and row templates stay small in every style. */
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GridTrack {
    Px(u16),
    Pct(u16),
    Fr(u16),
    Auto,
    MinContent,
    MaxContent,
}

pub const MAX_GRID_COLS: usize = 12;
/* Explicit row tracks kept from grid-template-rows; later ones drop. */
pub const MAX_GRID_ROWS: usize = 8;

/* repeat(auto-fill | auto-fit, ...): how many times the track repeats depends
 * on the container width, which the cascade does not know, so it records the
 * keyword and layout resolves the count. auto-fit additionally drops the
 * tracks no item lands in, so the occupied ones share the whole width. */
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AutoRepeat {
    Fill,
    Fit,
}
