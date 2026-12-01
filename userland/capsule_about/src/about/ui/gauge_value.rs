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

//! The value inside a gauge's ring. It sits in the ring's hole: a long one
//! ("1920x1080") at the full size ran across the stroke, so it steps down
//! until it clears the hole, and a size still too wide at the smallest step
//! that keeps it legible is stacked on two lines at its "x".

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::font::ttf::line_height;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text::{centre_top, left, width};

use super::metrics::metrics;
use super::mono::valid;

/// The smaller steps a value takes, the size it stacks at, and the air it
/// keeps inside the stroke, in logical pixels.
const STEPS: [f32; 3] = [24.0, 21.0, 19.0];
const STACKED_PX: f32 = 19.0;
const HOLE_AIR: u32 = 4;

/// The value centred at `centre` inside a ring of radius `r` and stroke `t`,
/// both in drawing pixels.
pub fn paint(fb: &mut PaintBuffer, centre: (u32, u32), (r, t): (u32, u32), value: &[u8]) {
    let s = scale();
    let text = valid(value);
    let hole = (r.saturating_sub(t) * 2).saturating_sub(s.px(HOLE_AIR));
    let steps = [metrics().value_px, s.font(STEPS[0]), s.font(STEPS[1]), s.font(STEPS[2])];
    if let Some(px) = steps.into_iter().find(|&px| width(text, px) <= hole) {
        centred(fb, centre, r, text, px, 0);
        return;
    }
    let stacked = s.font(STACKED_PX);
    let Some(at) = text.find('x') else {
        centred(fb, centre, r, text, stacked, 0);
        return;
    };
    let half = line_height(stacked).max(1) / 2;
    centred(fb, centre, r, &text[..at], stacked, -half);
    centred(fb, centre, r, &text[at + 1..], stacked, half);
}

// One line centred on the ring, moved `dy` from its middle.
fn centred(fb: &mut PaintBuffer, (cx, cy): (u32, u32), r: u32, line: &str, px: f32, dy: i32) {
    let top = centre_top(cy - r, r * 2, px) + dy;
    let w = width(line, px);
    left(fb, cx.saturating_sub(w / 2), top, line, roles().text, px);
}
