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

//! The spacing rules, independent of any drawing surface.

/// The height of the canvas lengths are drawn for.
pub const NOTCH: u32 = 1080;

/// A window is drawn at one to one, as on a canvas this high.
pub(super) const WINDOW_NOTCH: u32 = 720;

/// The lengths of this canvas are the shortest that hold the smallest type.
pub(super) const NARROW: u32 = 720;

/// The smallest body and hint em on any canvas: a small panel gets less
/// space around its text before it gets smaller text.
pub(super) const BODY_LEAST: f32 = 17.0;
pub(super) const HINT_LEAST: f32 = 14.0;

/// The rasteriser sizes a face by its line box, and that of Geist is this
/// many times its em, the size type is given in here.
pub const EM: f32 = 1.3;

/// `v` pixels of a canvas `NOTCH` high, where that takes `notch` pixels.
pub(super) fn scaled(v: u32, notch: u32) -> u32 {
    ((u64::from(v) * u64::from(notch) + u64::from(NOTCH / 2)) / u64::from(NOTCH)) as u32
}

/// First row and visible count when `room` rows fit, keeping `sel` visible.
pub fn window(rows: u32, room: u32, sel: u32) -> (u32, u32) {
    let shown = rows.min(room.max(1));
    let sel = sel.min(rows.saturating_sub(1));
    let first = sel.saturating_sub(shown / 2).min(rows - shown);
    (first, shown)
}
