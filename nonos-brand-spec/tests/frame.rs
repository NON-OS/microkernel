// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The shared frame grid: lengths scale with the height, the columns meet
//! the margins exactly, and the tones are the agreed opacities.

use nonos_brand_spec::grid::frame::{
    at, edge, white, COLUMNS, HAIRLINE_PERCENT, MARGIN, MARK_PERCENT, TELEMETRY_PERCENT,
};

#[test]
fn lengths_scale_with_the_height() {
    assert_eq!(at(MARGIN, 1080), 48);
    assert_eq!(at(MARGIN, 2160), 96);
    assert_eq!(at(MARGIN, 768), 34);
}

#[test]
fn columns_run_margin_to_margin() {
    for (w, h) in [(1024, 768), (1920, 1080), (3840, 2160)] {
        assert_eq!(edge(0, w, h), at(MARGIN, h));
        assert_eq!(edge(COLUMNS, w, h), w - at(MARGIN, h));
        let widths: Vec<u32> = (0..COLUMNS).map(|i| edge(i + 1, w, h) - edge(i, w, h)).collect();
        let (lo, hi) = (widths.iter().min().unwrap(), widths.iter().max().unwrap());
        assert!(hi - lo <= 1, "equal bands at {w}x{h}");
    }
}

#[test]
fn tones_are_the_agreed_opacities() {
    assert_eq!(white(HAIRLINE_PERCENT), 0xFF0F_0F0F);
    assert_eq!(white(MARK_PERCENT), 0xFF3F_3F3F);
    assert_eq!(white(TELEMETRY_PERCENT), 0xFF59_5959);
}
