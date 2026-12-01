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

//! The inset panel the input line is drawn on.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;

use crate::layout::Rect;
use crate::paint::constants::text_left;
use crate::paint::metrics::Metrics;
use crate::paint::shade::elevate;
use crate::term::theme::types::Theme;

/// How far, in logical pixels, the input bar rises above the line it holds;
/// it reaches one pixel further below it.
const BAR_RISE: u32 = 3;
/// Width of the bar's accent stripe, in logical pixels.
const STRIPE_W: u32 = 2;

// Warp-style input bar: an inset panel behind the prompt with a left
// accent stripe, drawn first so the prompt and text land on top.
pub(super) fn draw_bar(fb: &mut PaintBuffer, r: Rect, m: Metrics, t: &Theme) {
    let (s, inset) = (scale(), text_left());
    let bar_x = r.x + inset / 2;
    let bar_w = r.w.saturating_sub(inset);
    let bar_y = r.y.saturating_sub(s.px(BAR_RISE));
    let bar_h = m.lh + s.px(BAR_RISE + 1);
    fb.fill_rect(bar_x, bar_y, bar_w, bar_h, elevate(t.bg, 12));
    fb.fill_rect(bar_x, bar_y, s.px(STRIPE_W), bar_h, t.accent);
}
