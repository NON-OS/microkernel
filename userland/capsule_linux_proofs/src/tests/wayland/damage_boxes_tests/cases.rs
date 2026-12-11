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

//! Cases a client makes: rows said one by one are one box, two far apart stay
//! two, a fifth joins the box it grows least, and scale is taken as for one box.

use super::{add_all, Named};
use crate::damage::Damage;

#[test]
fn rows_said_one_by_one_are_one_box() {
    let rows: Vec<Named> = (0..30).map(|y| (0, 100 + y, 1300, 1)).collect();
    let (b, _) = add_all(&rows, 1);
    assert_eq!(b.iter().collect::<Vec<_>>(), [(0, 100, 1300, 130)]);
}

#[test]
fn a_selection_near_the_top_and_the_last_row_stay_two_boxes() {
    let (b, d) = add_all(&[(0, 40, 1300, 34), (0, 716, 1300, 34)], 1);
    assert_eq!(d, Damage::Rect(0, 40, 1300, 750), "the one box holds all 710 rows");
    assert_eq!(b.iter().collect::<Vec<_>>(), [(0, 40, 1300, 74), (0, 716, 1300, 750)]);
    let apart = b.apart((0, 0), (0, 40, 1300, 750)).expect("two");
    assert_eq!(apart.areas().1, 2);
}

#[test]
fn a_fifth_box_apart_joins_the_one_it_grows_least() {
    let four: [Named; 4] = [(0, 0, 10, 10), (500, 0, 10, 10), (0, 500, 10, 10), (500, 500, 10, 10)];
    let (b, _) = add_all(&four, 1);
    assert_eq!(b.count(), 4);
    let b = b.add((20, 0, 10, 10), 1);
    assert_eq!(b.count(), 4);
    assert!(b.iter().any(|c| c == (0, 0, 30, 10)), "{:?}", b.iter().collect::<Vec<_>>());
}

#[test]
fn boxes_are_taken_in_buffer_pixels_as_the_one_box_is() {
    for n in [
        (3, 4, 1, 1),
        (-5, -5, 20, 20),
        (0, 0, i32::MAX, i32::MAX),
        (1, 1, 0, 4),
        (i32::MAX, 0, 5, 5),
    ] {
        for scale in [1, 2, 3] {
            let (b, d) = add_all(&[n], scale);
            let one = b
                .iter()
                .next()
                .map_or(Damage::None, |(x0, y0, x1, y1)| Damage::Rect(x0, y0, x1, y1));
            assert_eq!(one, d, "{n:?} at {scale}");
        }
    }
}
