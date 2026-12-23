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
use nonos_toolkit::theme::roles;

use crate::pm::state::{Screen, State};

use super::chips;
use super::fit::sidebar_w;
use super::head_fit;
use super::metrics::metrics;
use super::search;
use super::text;

pub use super::status_bar::paint as status_bar;

/// The toolkit's box, so a screen painter can hand its rect to a widget.
pub use nonos_toolkit::widgets::Rect;

pub use super::pane_geom::pane_rect;

// The screen name holds the left of the head band, the search field the far
// right, and the meta line is measured back from the field's left edge, so a
// wider count shifts neither of them.
pub fn page_head(fb: &mut PaintBuffer, state: &State, meta: &[u8]) {
    let (r, m) = (roles(), metrics());
    let title_top = text::centred_top(m.pane_pad_top, m.head_h, m.title_px);
    if head_fit::head(fb.width, state.screen).title {
        let (x, label) = (sidebar_w(fb.width) + m.pane_pad_x, state.screen.nav_label());
        text::left(fb, x, title_top, label, r.text, m.title_px);
    }
    let meta_top = text::centred_top(m.pane_pad_top, m.head_h, m.body_px);
    let right_x = search::rect(fb.width, state.screen).0.saturating_sub(m.search_meta_gap);
    if meta_fits(fb.width, state.screen, right_x, text::width(fb, meta, m.body_px)) {
        text::right(fb, right_x, meta_top, meta, r.muted, m.body_px);
    }
    chips::paint(fb, state);
    search::paint(fb, state);
}

// The name, the chips and the meta line share the band left of the field. The
// others carry what the user acts on, so the count is the one that yields.
fn meta_fits(fb_w: u32, screen: Screen, right_x: u32, meta_w: u32) -> bool {
    let (head, m) = (head_fit::head(fb_w, screen), metrics());
    let end = match head.chips {
        Some(x) if head.folded => x + chips::fold_w(),
        Some(x) => x + chips::width(),
        None if head.title => {
            sidebar_w(fb_w) + m.pane_pad_x + text::width_of(screen.nav_label(), m.title_px)
        }
        None => sidebar_w(fb_w) + m.pane_pad_x,
    };
    end + m.search_meta_gap + meta_w <= right_x
}
