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

//! Where a click on the street sends the figure: the place in reach of
//! where it points, at the place itself, or else the street there, kept to
//! where the figure can stand.

use nonos_scene::{Renderer, Spot};

#[test]
fn a_click_on_a_place_sends_the_figure_to_the_place() {
    // At the start the camera is at the west end: column 64 is the console.
    let r = Renderer::new(243, 66);
    assert_eq!(r.pointed(70), (64.0, Some(Spot::Console)));
    assert_eq!(r.pointed(196), (200.0, Some(Spot::Sign)));
}

#[test]
fn a_click_on_bare_street_sends_it_there() {
    let r = Renderer::new(243, 66);
    let (x, spot) = r.pointed(130);
    assert_eq!((x, spot), (130.0, None));
}

#[test]
fn a_click_past_the_city_is_kept_to_where_the_figure_can_stand() {
    // A window wider than the city centres it, with bare edges either side.
    let r = Renderer::new(1400, 66);
    let (west, _) = r.pointed(0);
    let (east, _) = r.pointed(1399);
    assert!(west >= 14.0 && east <= 1040.0 - 14.0, "{west} .. {east}");
}
