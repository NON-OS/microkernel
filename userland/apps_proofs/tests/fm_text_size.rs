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

//! Files at every text size up to 200%, on every display scale: a list row
//! holds its name and the location line under it, the footer and a sidebar
//! row hold their line, and a grid card holds its glyph, its name and the
//! meta line under that; the recents, search and tags rows, their section
//! labels, the rows of the home, the info panel lines and the header control band
//! hold theirs; at the usual
//! size every band is its 1x size. Its own binary, so setting the scale and
//! the text size races no other test.

use apps_proofs::fm::header_slots::{strip, CRUMB_PX};
use apps_proofs::fm::layout::{
    font, grid_meta_dy, home_row_h, home_sub_dy, kv_adv, metrics, px, row_sub_dy, FOOT_PX,
    GRID_GLYPH, GRID_GLYPH_DY, GRID_META_PX, GRID_NAME_PX, HOME_SUB_PX, HOME_TITLE_PX, KV_PX,
    ROW_NAME_PX, ROW_SUB_PX, SIDE_LABEL_PX,
};
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::font::ttf::{line_height, text_scale};
use screen_row::{label_adv, line_box, list_row_h, row_text, LABEL_PX, SUB_PX, TITLE_PX};

// The lists' row geometry, mounted beside the layout it reads.
#[path = "../../capsule_file_manager/src/fm/screen_row_geom.rs"]
mod screen_row;

fn line(size: f32) -> u32 {
    line_height(font(size)).max(0) as u32
}

#[test]
fn every_text_size_stays_inside_its_band() {
    for q in [4, 5, 6, 8] {
        set_scale(q);
        text_scale::set_steps(1);
        let usual = metrics();
        let at = |n: u32| px(n);
        assert_eq!(
            (usual.row_h, usual.footer_h, usual.side_row_h, usual.grid_cell_h),
            (at(44), at(38), at(34), at(112)),
            "q={q}: the usual text size moved a band"
        );
        assert_eq!((row_sub_dy(), grid_meta_dy()), (at(22), at(26)), "q={q}: a second line");
        assert_eq!(strip().h, at(32), "q={q}: the header's control band");
        let others = (list_row_h(), label_adv(), line_box(), home_row_h(), home_sub_dy(), kv_adv());
        assert_eq!(others, (at(48), at(28), at(22), at(44), at(22), at(27)), "q={q}: a list");
        for steps in 0..text_scale::step_count() {
            text_scale::set_steps(steps);
            let (m, what) = (metrics(), format!("q={q} text size {steps}"));
            assert!(px(1) + line(ROW_NAME_PX) <= row_sub_dy(), "{what}: name over location");
            assert!(row_sub_dy() + line(ROW_SUB_PX) <= m.row_h, "{what}: a row's location");
            assert!(px(8) + line(FOOT_PX) <= m.footer_h, "{what}: the footer's line");
            assert!(line(SIDE_LABEL_PX) + px(4) <= m.side_row_h, "{what}: a sidebar label");
            let name_end = px(4) + line(GRID_NAME_PX);
            assert!(name_end <= grid_meta_dy(), "{what}: a card's name over its meta");
            let card = px(GRID_GLYPH_DY + GRID_GLYPH) + grid_meta_dy() + line(GRID_META_PX);
            assert!(card <= m.grid_cell_h, "{what}: a card's meta leaves the card");
            assert!(line(TITLE_PX) <= line_box(), "{what}: a list title over its sub line");
            let list = px(4) + line_box() + line(SUB_PX);
            assert!(list <= list_row_h(), "{what}: a list row's sub line leaves the row");
            assert!(line(LABEL_PX) <= label_adv(), "{what}: a section label");
            let (_, title_y, sub_y) = row_text(0, 0);
            assert_eq!(sub_y - title_y, line_box(), "{what}: the painter's sub line");
            assert!(px(1) + line(HOME_TITLE_PX) <= home_sub_dy(), "{what}: home title");
            assert!(home_sub_dy() + line(HOME_SUB_PX) <= home_row_h(), "{what}: a home row");
            assert!(line(KV_PX) <= kv_adv(), "{what}: an info line");
            let (band, tools) = (strip().h, line_height(strip().px).max(0) as u32);
            assert!(tools <= band && line(CRUMB_PX) <= band, "{what}: a header label");
            // Where header_layout::tool_y puts the band: centred, 6 px down.
            let bottom = (m.header_h - band) / 2 + px(6) + band;
            assert!(bottom <= m.header_h, "{what}: the control band leaves the header");
        }
        text_scale::set_steps(1);
    }
    set_scale(4);
}
