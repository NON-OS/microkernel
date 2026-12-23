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

//! Where a screen of either side starts: the press table cleared, the left
//! column drawn for the side and place on show, and the main area inside
//! the design's margins returned.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use crate::wallet::look::pen::px;
use crate::wallet::look::sidebar::{main_area, sidebar};
use crate::wallet::look::sidebar_foot::foot;
use crate::wallet::screen::hits;
use crate::wallet::state::side::lit;
use crate::wallet::state::State;

/// The main area's margins: 56 at the sides, 44 above and below.
pub const SIDE: u32 = 56;
pub const TOP: u32 = 44;

pub fn begin(state: &State, fb: &mut PaintBuffer) -> Rect {
    hits::clear();
    let place = lit(state.view, state.shield_ui.screen, state.shield_ui.from);
    sidebar(fb, state.side, place, &foot(state));
    let main = main_area(fb);
    let c = inset(main);
    crate::wallet::look::scroll::begin(state.scroll, main, c);
    c
}

/// `r` less the main area's margins.
pub fn inset(r: Rect) -> Rect {
    let (s, t) = (px(SIDE), px(TOP));
    Rect::new(r.x + s, r.y + t, r.w.saturating_sub(2 * s), r.h.saturating_sub(2 * t))
}
