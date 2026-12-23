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

//! A larger window grows every line of the Proofs pages by one factor, from
//! full HD to 4K. Its own binary, so setting the scale races no other test.

use apps_proofs::about::ui::metrics::zoom;
use apps_proofs::about::ui::proofs::sizes::{pane, Sizes};
use nonos_toolkit::design::scale::set_scale;

#[test]
fn the_lines_keep_their_size_against_the_window_from_full_hd_to_4k() {
    set_scale(4);
    let of = |w, h| (Sizes::of(w, h), zoom(w, h));
    let (small, a) = of(1920, 1080);
    for (w, h) in [(2560, 1440), (3840, 2160)] {
        let (large, b) = of(w, h);
        let by = b / a;
        assert!((by - h as f32 / 1080.0).abs() < 0.01, "{w}x{h} grows by {by}");
        for (s, l) in [(small.title, large.title), (small.label, large.label)] {
            assert!((l - s * by).abs() < 0.01, "{w}x{h}: {l} for {s}");
        }
        assert!(pane(w, h, &large).w > w * 7 / 10, "{w}x{h}: the lines fill the window");
    }
}
