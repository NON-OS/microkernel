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

//! A row with a short name over a long location: the location runs on past
//! the end of the name, as far as the name column, rather than being cut to
//! the width of the name above it. Its own binary, so setting the scale races
//! no other test.

use files_screen_proofs::fm::entries::build_entries;
use files_screen_proofs::fm::layout::{font, metrics, px, row_sub_dy, ROW_NAME_PX};
use files_screen_proofs::fm::list_cols::cols;
use files_screen_proofs::fm::paint_row::row_body;
use files_screen_proofs::fm::state::State;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text;

const PREFIX: &str = "/Documents/Letters/Landlord/";

#[test]
fn the_location_runs_past_a_short_name() {
    set_scale(5);
    let mut s = State::new();
    s.entries = build_entries(PREFIX, &[format!("{PREFIX}a.md")]);
    let (cw, h) = (px(700), metrics().row_h);
    let mut px_buf = vec![0u32; (cw * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px_buf, stride_words: cw, width: cw, height: h };
    row_body(&s, &mut fb, 0, 0, 0, cw);
    // Past the name and a gap, up to the end of the name column, on the
    // location line only.
    let c = cols(0, cw);
    let name_end = c.tile_x + px(60) + text::width("a.md", font(ROW_NAME_PX)) + px(8);
    let (top, muted) = (row_sub_dy(), roles().muted.argb() & 0x00FF_FFFF);
    let inked = (top..h)
        .flat_map(|y| (name_end..c.tag_end).map(move |x| (x, y)))
        .filter(|&(x, y)| px_buf[(y * cw + x) as usize] & 0x00FF_FFFF == muted)
        .count();
    assert!(inked > 0, "no location drawn past the name, from x {name_end} to {}", c.tag_end);
}
