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

//! The Downloads page at the largest text size: every extension tile is
//! as wide as its label at that size, so four letters stay inside it.
//! Its own binary, so the scale and the text size race no other test.

use capsule_browser_proofs::browser::pages::cells::{px, TILE, WIDE_TILE};
use capsule_browser_proofs::browser::pages::downloads::tile_w;
use nonos_app_skeleton::measure_ttf;
use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::font::ttf::text_scale;

fn exts() -> impl Iterator<Item = String> {
    ["ZIP", "WEBM", "PDF"].into_iter().map(String::from)
}

#[test]
fn the_downloads_page_reads_whole_at_the_largest_text_size() {
    set_scale(4);
    text_scale::set_steps(1);
    assert_eq!(tile_w(exts()), px(WIDE_TILE), "the tiles keep their width at 1x text");
    text_scale::set_steps(text_scale::step_count() - 1);
    let body = scale().font(TextRole::Body.px());
    let need = measure_ttf("WEBM", body) + px(TILE) / 4;
    assert!(need > px(WIDE_TILE), "four letters outgrow the tile at the largest size");
    assert_eq!(tile_w(exts()), need, "every tile takes the widest label's width");
    text_scale::set_steps(1);
}
