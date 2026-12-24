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

//! The unit of the lock screen: drawing pixels per logical pixel, and what the
//! chosen Text size adds to a line of its clock, its date (and the prompt
//! title) and its body text, so the geometry moves each by its growth.

use nonos_toolkit::font::ttf::{line_extra, text_scale};

use crate::render::ui_font::{px, scaled, TITLE_PX, UI_PX};
use crate::state::lock::geometry::{Grow, Unit};

/// The size of the clock, in logical points.
pub const TIME_PX: f32 = 64.0;

pub fn unit() -> Unit {
    let grow = |size: f32| line_extra(scaled(size));
    // px(4) is the display scale in quarters (ui_font/scale.rs).
    Unit {
        q: px(4),
        text: text_scale::scale(),
        grow: Grow { time: grow(TIME_PX), date: grow(TITLE_PX), ui: grow(UI_PX) },
    }
}
