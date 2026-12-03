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
//! The band's marks are glyphs, each set pixel in its colour (on or dim), the

//! No window shows through the band, whichever marks are lit.

use super::band_glyph_tests::{drawn, H, W, WINDOW};
use crate::frame_pacer::indicator_band::band;

#[test]
fn no_window_shows_in_the_band() {
    let b = band(W, H);
    for on in [[false; 5], [true; 5]] {
        let px = drawn(on);
        let mut inside = (0..b.height).flat_map(|y| (b.x..W).map(move |x| (y * W + x) as usize));
        assert!(inside.all(|i| px[i] != WINDOW));
        assert_eq!(px[(b.height * W + b.x) as usize], WINDOW, "the window below the band");
    }
}
