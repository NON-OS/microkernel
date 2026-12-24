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

//! Row: `label_rect` lies in the box, and never in the room `trailing_rect`
//! keeps for the app's control, so lines an app draws there clear it.

use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::widgets::Rect;

use super::boxes::{boxes, within};
use super::row::variants;
use super::serial::{serial, SCALES};

fn overlaps(a: Rect, b: Rect) -> bool {
    let (ax, bx) = (a.x + a.w, b.x + b.w);
    a.w > 0 && b.w > 0 && a.x < bx && b.x < ax && a.y < b.y + b.h && b.y < a.y + a.h
}

#[test]
fn row_label_rect_is_in_the_box_and_clear_of_the_trailing_room() {
    let _g = serial();
    let mut fails = Vec::new();
    for q in SCALES {
        set_scale(q);
        for (name, row) in variants() {
            for at in boxes(row.size()) {
                let (label, free) = (row.label_rect(at), row.trailing_rect(at));
                if !within(label, at) {
                    fails.push(format!("{name} at {q}/4: {label:?} outside {at:?}"));
                }
                if overlaps(label, free) {
                    fails.push(format!("{name} at {q}/4: {label:?} overlaps {free:?}"));
                }
            }
        }
    }
    set_scale(SCALES[0]);
    assert!(fails.is_empty(), "{} cases\n{}", fails.len(), fails.join("\n"));
}
