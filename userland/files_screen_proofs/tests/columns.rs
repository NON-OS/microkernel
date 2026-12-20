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

//! The list columns on every pane width the window can be given: the name
//! column keeps its minimum while any meta column is shown, no shown column
//! starts left of the tile or overlaps the next, and the columns shown are a
//! suffix of Type, Size, Modified, so the most useful one goes last. Its
//! own binary, so setting the scale races no other test.

use files_screen_proofs::fm::list_cols::cols;
use nonos_toolkit::design::scale::set_scale;

/// The name column floor of list_cols, at one drawing pixel per logical one.
const NAME_MIN: u32 = 120;

#[test]
fn the_name_column_keeps_its_room_before_a_meta_column_shows() {
    for q in [4, 5, 6, 8] {
        set_scale(q);
        let floor = (NAME_MIN * q + 2) / 4;
        for cw in (120..2400).step_by(7) {
            let c = cols(300, cw);
            let shown: Vec<bool> = c.cols[1..].iter().map(|col| col.shown()).collect();
            let at = format!("q={q} cw={cw} shown={shown:?}");
            assert!(shown.windows(2).all(|p| !p[0] || p[1]), "{at}: not a suffix");
            if shown.iter().any(|&s| s) {
                assert!(c.cols[0].w >= floor, "{at}: name {} under {floor}", c.cols[0].w);
            }
            let mut edge = c.tile_x;
            for col in c.cols[1..].iter().filter(|col| col.shown()) {
                assert!(col.x >= edge, "{at}: {} starts at {} before {edge}", col.label, col.x);
                edge = col.x + col.w;
            }
        }
    }
}
