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

//! The Neon look graded at its own size reaches the screen as the frame
//! graded whole: in every art direction, moving and still, over frames that
//! carry a trail, at the 1080p window, and still at the 4K one. A frame past
//! grade::HALF_AT keeps its trail a cell to each 2x2 block, so with motion
//! the whole 4K frame graded is no longer the reference: the Neon look
//! picture, under it, keeps a cell to each pixel.

use city_neon::iso::TILE;
use city_neon::Neon;
use nonos_toolkit::design::city_theme::CITY_THEMES;

use super::neon::neon_city;
use crate::city::grade::{Grade, HALF_AT};
use crate::city::looks::{Look, Looks, NEON_OUT};

#[test]
fn the_neon_look_graded_small_is_the_frame_graded_whole() {
    let city = neon_city();
    for (w, h) in [(1916u32, 994u32), (3836, 1994)] {
        for theme in 0..CITY_THEMES.len() {
            for moving in [true, false].into_iter().filter(|&m| !m || ((w * h) as usize) <= HALF_AT)
            {
                let (mut looks, mut plain, mut whole) =
                    (Looks::default(), Neon::default(), Grade::default());
                let (sw, sh, k) = screen(w as usize, h as usize);
                let n = (w * h) as usize;
                let (mut got, mut want) = (vec![0u32; n], vec![0u32; n]);
                for frame in 0..3u64 {
                    let at = (city.t_ms, frame * 16);
                    looks.tone = (theme, moving);
                    looks.draw(Look::Neon, &city, at, (&mut got, w as usize), (w, h)).unwrap();
                    looks.grade.apply(&CITY_THEMES[theme], (&mut got, w as usize), (w, h), moving);
                    plain.render_with(&city, at, (TILE * 4, TILE * 4), NEON_OUT, sw, sh);
                    let off = ((w as usize - sw * k) / 2, (h as usize - sh * k) / 2);
                    plain.present(&mut want, w as usize, (w as usize, h as usize), off, k);
                    whole.apply(&CITY_THEMES[theme], (&mut want, w as usize), (w, h), moving);
                    assert!(got == want, "{w}x{h} theme {theme} moving={moving} frame {frame}");
                }
            }
        }
    }
}

/// The Neon picture size and scale in a `w` by `h` window, as the look
/// lays it: at most 540 rows, each a whole number of screen rows.
fn screen(w: usize, h: usize) -> (usize, usize, usize) {
    let k = h.div_ceil(540).max(2);
    (w / k, h / k, k)
}
