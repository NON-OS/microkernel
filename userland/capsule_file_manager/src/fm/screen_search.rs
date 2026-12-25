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

extern crate alloc;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::roles;

use super::file_color::color;
use super::file_kind::kind_of_name;
use super::filetype::Kind;
use super::layout::{font, metrics, px};
use super::recents_chip_paint::paint_chips;
use super::recents_group::parent_of;
use super::screen_list::Line;
use super::screen_row::{empty_state, screen_row, section_label};
use super::search_hl::highlight;
use super::sidebar_rows::base_label;
use super::state::State;
use super::target::Target;
use super::target_at::look;

#[path = "screen_search/hits.rs"]
mod hits;
#[path = "screen_search/job.rs"]
mod job;

pub use hits::{run_search, search_chip_row, search_lines, stop_search, tick_search};
pub use job::Search;

pub fn paint_search(state: &State, fb: &mut PaintBuffer) {
    let m = metrics();
    let x = m.sidebar_w + m.pad_x;
    let w = fb.width.saturating_sub(m.sidebar_w + m.pad_x * 2);
    if state.query.is_empty() {
        let (y, quiet) = ((m.header_h + px(24)) as i32, roles().quiet.argb());
        let _ = fb.text_ttf(x as i32, y, "Type to search the store.", quiet, font(18.0));
        return;
    }
    if state.hits.is_empty() {
        empty_state(
            fb,
            x,
            m.header_h + px(40),
            w,
            "No matches",
            "Nothing in the store matches that.",
        );
        return;
    }
    section_label(fb, x, m.header_h + px(16), "MATCHES");
    paint_chips(state, fb, &search_chip_row(state), state.hit_filter);
    for (i, line) in search_lines(state).iter().enumerate() {
        match line.head {
            Some(text) => {
                section_label(fb, x, line.y, text);
            }
            None => paint_hit(state, fb, (x, w), i, line),
        }
    }
}

// The band goes down first and `screen_row` draws its glyphs over it, so the
// highlight sits behind the text rather than replacing the pixels under it.
fn paint_hit(state: &State, fb: &mut PaintBuffer, (x, w): (u32, u32), i: usize, line: &Line) {
    let path = line.path.as_str();
    highlight(fb, x, line.y, path, state.query.as_str());
    let title = base_label(path);
    let row = (title.as_str(), parent_of(path), line.meta.as_str());
    let tint = if line.dir { color(Kind::Dir) } else { color(kind_of_name(path)) };
    screen_row(fb, (x, line.y, w), row, line.dir, tint, look(state, Target::Line(i)));
}
