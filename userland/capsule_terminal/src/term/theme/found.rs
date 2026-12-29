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

//! The grounds under a search match and under the selection. A match leans
//! from the theme's ground towards its quiet ink, as far as it can while the
//! text colour on it still clears the body floor, so a theme with little
//! contrast to spare takes a fainter wash. Text on either is drawn in the
//! text colour (paint/vt/fill.rs): a program's own colours and the status
//! inks fall under 4.5:1 on them in most themes.

use nonos_toolkit::theme::contrast::{at_least, BODY};
use nonos_toolkit::theme::derive::{mix, opaque};

use super::types::Theme;

/// How far, of 255, a match leans towards the quiet ink at most, and the
/// step it backs off by while the text on it would not read.
const REACH: u8 = 150;
const STEP: usize = 6;

pub fn found(t: &Theme) -> u32 {
    lean(t, t.run, REACH)
}

/// The ground moved towards `ink`, `reach` at most and only as far as the
/// text on it still reads.
fn lean(t: &Theme, ink: u32, reach: u8) -> u32 {
    let to = |s: u8| opaque(mix(t.bg, ink, s));
    let mut steps = (0..=reach).rev().step_by(STEP).map(to);
    steps.find(|&c| at_least(t.fg, c, BODY)).unwrap_or(opaque(t.bg))
}

/// How far, of 255, the selection leans from the ground to the accent at most.
const SELECTION: u8 = 90;

pub fn selection(t: &Theme) -> u32 {
    lean(t, t.accent, SELECTION)
}
