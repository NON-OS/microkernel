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

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::icons::IconId;
use nonos_toolkit::widgets::{Field, Rect};

use crate::pm::state::{Screen, State};

use super::hit::Target;
use super::hover_look::look;
use super::metrics::metrics;
use super::text;

/// The hint of the empty field.
pub const PLACEHOLDER: &str = "Filter processes";

// The one geometry the painter and the hit test both read. The field takes the
// far right of the head band, centred in it, so the meta line can be measured
// back from its left edge. `head_fit` shares the band out.
pub fn rect(fb_w: u32, screen: Screen) -> (u32, u32, u32, u32) {
    let ((y, h), (x, w)) = (band(), super::head_fit::head(fb_w, screen).search);
    (x, y, w, h)
}

/// The field top and height: what `rect` places it at, without measuring
/// the title and chips its left edge depends on.
pub fn band() -> (u32, u32) {
    let m = metrics();
    (m.pane_pad_top + m.head_h.saturating_sub(m.search_h) / 2, m.search_h)
}

/// The toolkit field over the whole box `rect` gives the hit test, drawing
/// the magnifier inside its own body. The caret is at the end, where typing
/// adds. The field draws the hover of the pointer while it is not focused.
pub fn paint(fb: &mut PaintBuffer, state: &State) {
    let (x, y, w, h) = rect(fb.width, state.screen);
    let focused = state.query_focused();
    let query = text::valid(state.query());
    Field::new(query)
        .icon(IconId::SettingsSearch)
        .placeholder(PLACEHOLDER)
        .caret(focused.then_some(query.len()))
        .state(look(state, |t| t == Target::Search, focused))
        .draw(fb, Rect { x, y, w, h });
}
