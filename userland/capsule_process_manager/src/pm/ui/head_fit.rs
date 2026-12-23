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

//! How the head band is shared between the screen name, the filter chips and
//! the search field. With room for all three each is whole. Without it the
//! name goes first, since the lit entry of the sidebar says it too, then the
//! chips fold into one that steps through the filters, and only then does the
//! field get less than its hint needs. None is ever drawn over another.

use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::size::{FIELD_ICON, SPACE};

use crate::pm::state::Screen;

use super::chips::{fold_w, listed, width};
use super::fit::{inspector, sidebar_w};
use super::metrics::metrics;
use super::search::PLACEHOLDER;
use super::text;

/// The band of one screen at one width, in window coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Head {
    /// Whether the screen name is drawn.
    pub title: bool,
    /// Where the chips start, on a screen that has them.
    pub chips: Option<u32>,
    /// Whether they are folded into one.
    pub folded: bool,
    /// The field's left edge and width.
    pub search: (u32, u32),
}

/// The width the field shows its whole hint at.
pub fn search_min() -> u32 {
    let (s, m) = (scale(), metrics());
    let ink = s.px(FIELD_ICON) + s.px(u32::from(SPACE.sm)) + s.px(u32::from(SPACE.md)) * 2;
    m.search_min_w.max(ink + text::width_of(PLACEHOLDER.as_bytes(), m.body_px))
}

pub fn head(fb_w: u32, screen: Screen) -> Head {
    let (m, least) = (metrics(), search_min());
    let gap = m.search_meta_gap;
    let right = if inspector(screen, fb_w) { fb_w.saturating_sub(m.inspector_w) } else { fb_w };
    let (left, limit) = (sidebar_w(fb_w) + m.pane_pad_x, right.saturating_sub(m.pane_pad_x));
    let room = limit.saturating_sub(left);
    let name = text::width_of(screen.nav_label(), m.title_px) + gap;
    let strips = if listed(screen) { [width() + gap, fold_w() + gap] } else { [0, 0] };
    let ways = [(true, 0), (false, 0), (true, 1), (false, 1)];
    let used = |(title, k): (bool, usize)| strips[k] + if title { name } else { 0 };
    let way = ways.into_iter().find(|w| used(*w) + least <= room).unwrap_or((false, 1));
    let w = room.saturating_sub(used(way)).min(m.search_w.max(least));
    Head {
        title: way.0,
        chips: listed(screen).then(|| left + if way.0 { name } else { 0 }),
        folded: way.1 == 1,
        search: (limit.saturating_sub(w), w),
    }
}
