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
use nonos_toolkit::font::ttf::line_height;
use nonos_toolkit::icons::{draw, IconId};
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text;

use crate::settings::state::State;

use super::bytes::as_str;
use super::metrics::metrics;
use super::note_wrap::{lines_at, page_head_w};
use super::results;
use super::valbuf::ValBuf;

/// How tall the head of the results for `query`, `n` of them, stands in a
/// window `win_w` wide: the title, then the summary in as many lines as it
/// needs, and never shorter than a page's head band.
pub fn height(query: &str, n: usize, win_w: u32) -> u32 {
    let (m, mut sub) = (metrics(), ValBuf::new());
    summary(&mut sub, query, n);
    let lines = lines_at(sub.as_str(), page_head_w(win_w), m.subtitle_px, |_| {});
    let below = lines.max(1) * line_height(m.subtitle_px).max(0) as u32;
    m.head_h.max(line_height(m.title_px).max(0) as u32 + m.head_line_gap + below)
}

/// The height of the head of the search on show in `state`.
pub fn height_for(state: &State) -> u32 {
    let query = as_str(state.search.text.as_slice());
    height(query, results::count(query), state.win_w)
}

/// The head at `top`: the title, then the summary wrapped to the pane, as
/// many lines as `height` gave it.
pub fn paint(fb: &mut PaintBuffer, query: &str, n: usize, top: i32) {
    let (r, m) = (roles(), metrics());
    let x = m.pane_pad_x;
    if top >= 0 {
        draw(fb, IconId::SettingsSearch, x, top as u32, m.head_icon, r.accent.argb());
    }
    let text_x = x + m.head_icon + m.head_icon_gap;
    text::left(fb, text_x, top, "Search", r.text, m.title_px);
    let mut below = top + line_height(m.title_px) + m.head_line_gap as i32;
    let mut sub = ValBuf::new();
    summary(&mut sub, query, n);
    let (room, step) = (fb.width.saturating_sub(text_x + x), line_height(m.subtitle_px));
    lines_at(sub.as_str(), room, m.subtitle_px, |line| {
        text::left(fb, text_x, below, line, r.muted, m.subtitle_px);
        below += step;
    });
}

fn summary(sub: &mut ValBuf, query: &str, n: usize) {
    if n == 0 {
        sub.push_str("No setting matches \"");
        sub.push_str(query);
        sub.push_str("\".");
        return;
    }
    sub.push_u32(n as u32);
    sub.push_str(if n == 1 { " setting matches \"" } else { " settings match \"" });
    sub.push_str(query);
    sub.push_str("\".");
}
