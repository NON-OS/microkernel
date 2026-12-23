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
//! The Music window's layout at its edges, at 1x: a groove of no width asks
//! for nothing, the rail shows from exactly its threshold width, a row of
//! cards fills the page to the pixel its rounding allows, and the shelves
//! shown are every one that fits, to the last pixel, and none on a page
//! too short to hold one.

use apps_proofs::audio_ui::geometry::{permille, shell, Rect, RAIL_FROM, RAIL_W};
use apps_proofs::audio_ui::screen::home_geom::{card_rect, cols, shelves};

#[test]
fn a_groove_of_no_width_asks_for_nothing() {
    assert_eq!(permille(Rect::new(10, 0, 0, 8), 40), 0);
}

#[test]
fn the_rail_shows_from_exactly_its_threshold() {
    assert_eq!(shell(RAIL_FROM as u32, 800).rail.w, RAIL_W);
    assert_eq!(shell(RAIL_FROM as u32 - 1, 800).rail.w, 0);
}

#[test]
fn a_row_of_cards_fills_the_page() {
    for w in (300..1600).step_by(37) {
        let r = Rect::new(20, 0, w, 900);
        let last = card_rect(r, 0, cols(r) - 1);
        assert!(last.right() <= r.right(), "{w}: inside the page");
        assert!(last.right() >= r.right() - cols(r), "{w}: short only by the rounding");
    }
}

#[test]
fn every_shelf_that_fits_is_shown_and_none_taller() {
    for h in 200..1400 {
        let r = Rect::new(0, 0, 900, h);
        let n = shelves(r);
        for s in 0..n {
            assert!(card_rect(r, s, 0).bottom() <= r.bottom(), "{h}: shelf {s} fits");
        }
        if n < 3 {
            let next = card_rect(r, n, 0);
            assert!(next.bottom() > r.bottom() || next.h <= 0, "{h}: shelf {n} would not fit");
        }
    }
}

#[test]
fn a_shelf_is_as_tall_as_its_cards_however_much_room_is_left() {
    let tall = |h: i32| card_rect(Rect::new(0, 0, 900, h), 0, 0).h;
    assert_eq!(tall(1200), tall(1400), "spare room does not stretch a shelf");
}
