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

pub use super::areas::{band_commit, bubble_at, bubble_band, bubble_h};
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::widgets::Rect;

use crate::browser::ui::rect::{area, Rect as Area};
use crate::browser::ui::toolbar_geom::{buttons, ToolbarGeom};

/* Where the address pill sits inside the toolbar, in pixels from its top
 * left corner. The painters and the hit tests both read these, so what is
 * drawn and what a click finds can never disagree, at any window width. */

/* Address text size, in logical pixels. */
pub const TEXT_PX: f32 = 15.0;

/// The address text size at the display scale.
pub fn text_px() -> f32 {
    scale().font(TEXT_PX)
}

/// The truncated-page notice's room at the display scale and text size:
/// its words measured as they are drawn, so a larger text size is not cut.
pub fn notice_w() -> u32 {
    super::notice::room(super::notice::TRUNCATED)
}

/* The pill of the toolbar `bar`, from the toolbar geometry its painter and
 * its click handler read. */
pub fn pill_rect(bar: Area) -> Rect {
    area(toolbar(bar).pill)
}

/* The box the address text is drawn, measured and clicked in, short of
 * the route badge and, on a page cut short, of the notice. */
pub fn pill_text(bar: Area, notice: bool) -> Rect {
    let t = area(toolbar(bar).text);
    Rect { w: t.w.saturating_sub(if notice { notice_w() } else { 0 }), ..t }
}

fn toolbar(bar: Area) -> ToolbarGeom {
    buttons(Area::new(0, 0, bar.w, bar.h))
}
