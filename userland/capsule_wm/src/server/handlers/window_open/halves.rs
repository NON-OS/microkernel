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

//! The halves of the screen a window takes. A half's visible edge, the
//! frame and not the shadow drawn round it, stands one gap from each edge of
//! the work area and the same gap from the other half, so two windows side
//! by side read as one even grid. A work area narrower than `NARROW_W` has
//! no room for two: each half is then the whole width, with the same gap.
//!
//! Pure and shared: the window manager opens a window on a free half
//! (open_rule.rs) and the app skeleton puts one there on Super and an arrow
//! (runner/snap_rule.rs mounts this file), so both land on the same pixel.

/// A rect in pixels: x, y, width, height.
pub type Area = (u32, u32, u32, u32);

/// The gap at one to one, between a window's visible edge and the work
/// area's edges, and between the two halves.
pub const GAP: u32 = 16;

/// The shadow round a frame at one to one: the toolkit's `SHADOW_MARGIN`
/// (decorations/metrics.rs). A window's rect holds it, so the rect stands
/// that far outside the gap on every side.
pub const SHADOW: u32 = 10;

/// A work area narrower than this takes the whole width instead of halves.
pub const NARROW_W: u32 = 1280;

/// `v` at `quarters` of display scale, rounded as the toolkit's `at`.
pub fn at(v: u32, quarters: u32) -> u32 {
    v.saturating_mul(quarters.max(4)).saturating_add(2) / 4
}

/// Which half.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Half {
    Left,
    Right,
}

/// The window rect of `half` of `work` on a display of `quarters` of scale.
/// The right half takes the odd pixel.
pub fn half(half: Half, work: Area, quarters: u32) -> Area {
    let (x, y, w, h) = work;
    let (g, m) = (at(GAP, quarters), at(SHADOW, quarters));
    let top = y + g - m;
    let tall = h.saturating_sub(2 * g) + 2 * m;
    if w < NARROW_W {
        return (x + g - m, top, w.saturating_sub(2 * g) + 2 * m, tall);
    }
    let inner = w.saturating_sub(3 * g);
    let left = inner / 2;
    match half {
        Half::Left => (x + g - m, top, left + 2 * m, tall),
        Half::Right => (x + 2 * g + left - m, top, inner - left + 2 * m, tall),
    }
}
