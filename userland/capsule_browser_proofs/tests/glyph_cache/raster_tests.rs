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
//! The area a glyph box is held to before it is rasterised: an extent that
//! is not a number counts as too large, as an infinite one does, rather than
//! as no pixels, which passed every cap and left the rasteriser to subtract
//! edges an i32 cannot hold.

use super::raster::{box_area, MAX_GLYPH_AREA};

#[test]
fn an_extent_that_is_not_a_number_is_too_large() {
    assert_eq!(box_area(f32::NAN, 10.0), u64::MAX);
    assert_eq!(box_area(10.0, f32::NAN), u64::MAX);
    assert_eq!(box_area(f32::NAN, f32::NAN), u64::MAX);
    assert!(box_area(f32::NAN, 0.0) > MAX_GLYPH_AREA);
}

#[test]
fn an_infinite_extent_is_too_large() {
    assert_eq!(box_area(f32::INFINITY, 1.0), u64::MAX);
    assert_eq!(box_area(1.0, f32::NEG_INFINITY), u64::MAX);
}

#[test]
fn a_finite_box_counts_its_pixels() {
    assert_eq!(box_area(3.0, 4.0), 12);
    assert_eq!(box_area(1024.0, 1024.0), MAX_GLYPH_AREA);
    assert_eq!(box_area(-1.0, 5.0), 0);
}
