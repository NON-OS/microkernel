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

use nonos_toolkit::design::scale::scale;
use nonos_toolkit::font::ttf::text_scale;

/// Device px per CSS px, in quarters: the display's scale times the text
/// size the system asks for. A page is laid out in CSS px, so a larger
/// text size zooms the whole page, its text, boxes and images together,
/// and reflows it to the narrower CSS width that leaves, as a browser's own
/// zoom does. Scaling the text alone would overflow every box sized for it.
pub fn page_q() -> u32 {
    let q = u64::from(scale().quarters()) * u64::from(text_scale::scale());
    let one = u64::from(text_scale::ONE);
    ((q + one / 2) / one).max(1) as u32
}

/// `v` CSS px in device px at `q` quarters, rounded as `Scale::px` rounds.
pub fn to_device(v: i32, q: u32) -> i32 {
    (v as i64 * q as i64 + 2).div_euclid(4).clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

/// `v` device px in CSS px at `q` quarters.
pub fn to_css(v: i32, q: u32) -> i32 {
    (v as i64 * 4).div_euclid(q.max(1) as i64) as i32
}

/// `v` CSS px in device px at the page's scale (page_q).
pub fn device_px(v: i32) -> i32 {
    to_device(v, page_q())
}

/// `v` device px in CSS px at the page's scale (page_q).
pub fn css_px(v: i32) -> i32 {
    to_css(v, page_q())
}
