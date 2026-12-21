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

//! The keyboard's ring on a page: it stands clear of the element Tab
//! reached at every display scale, moves with the page as it scrolls, and
//! its bars stay inside both the ring and the page area, so a ring partly
//! off screen draws only what shows. Its own binary, so setting the scale
//! races no other test.

use capsule_browser_proofs::browser::ui::focus_ring_geom::{frame_bars, ring_box, ring_pad};
use nonos_toolkit::design::scale::set_scale;

fn inside(bar: [u32; 4], r: [i32; 4]) -> bool {
    let [x, y, w, h] = bar.map(|v| v as i32);
    x >= r[0] && y >= r[1] && x + w <= r[0] + r[2] && y + h <= r[1] + r[3]
}

#[test]
fn the_ring_stands_clear_moves_with_the_page_and_clips() {
    for q in [4, 5, 6, 8] {
        set_scale(q);
        let (b, pad) = ([100, 300, 80, 20], ring_pad());
        assert!(pad > 0, "q={q}");
        let r = ring_box(b, 0);
        assert_eq!(r, [100 - pad, 300 - pad, 80 + 2 * pad, 20 + 2 * pad], "q={q}");
        assert_eq!(ring_box(b, 120)[1], r[1] - 120, "q={q}: the ring scrolls with the page");
        let bars = frame_bars(r, 2, 1280, 800);
        assert_eq!(bars.len(), 4, "q={q}");
        assert!(bars.iter().all(|&bar| inside(bar, r)), "q={q}: {bars:?} in {r:?}");
        let edge = ring_box([-30, 10, 80, 20], 0);
        let clipped = frame_bars(edge, 2, 1280, 800);
        assert_eq!(clipped.len(), 3, "q={q}: the left bar is off the page");
        assert!(clipped.iter().all(|b| b[0] + b[2] <= 1280 && b[1] + b[3] <= 800));
        assert!(frame_bars(ring_box(b, 2000), 2, 1280, 800).is_empty(), "q={q}: scrolled away");
    }
    set_scale(4);
}
