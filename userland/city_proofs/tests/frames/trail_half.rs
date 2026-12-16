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
//! What a trail kept a cell to each 2x2 block (grade::HALF_AT, a frame past
//! 4 MP: 4K) changes on screen, against a trail kept a cell to each pixel:
//! the ASCII look at 3840x2160 drawn and graded over frames with its
//! decoration moving. Each cell keeps the brightest of its block, so a
//! pixel is never darker than with a cell of its own, and only where a
//! trail fades is it any brighter.

use nonos_toolkit::design::city_theme::CITY_THEMES;

use super::neon::neon_city;
use crate::city::grade::{persist, scale, Grade, HALF_AT};
use crate::city::looks::{Look, Looks};

const W: usize = 3840;
const H: usize = 2160;

#[test]
fn a_halved_trail_is_the_full_one_but_where_it_fades_brighter() {
    const { assert!(W * H > HALF_AT, "4K keeps its trail halved") };
    let city = neon_city();
    let mut px = vec![0u32; W * H];
    let (mut differ, mut most, mut seen) = (0usize, 0u32, 0usize);
    for theme in CITY_THEMES.iter().filter(|t| t.persist > 0) {
        for look in [Look::Ascii, Look::Model, Look::Blueprint] {
            let (mut looks, mut grade, mut held) =
                (Looks::default(), Grade::default(), vec![0u32; W * H]);
            for frame in 0..4u64 {
                let at = (city.t_ms.saturating_sub(4_000) + frame * 1_000, frame * 16);
                looks.draw(look, &city, at, (&mut px, W), (W as u32, H as u32)).unwrap();
                let drawn = px.clone();
                grade.apply(theme, (&mut px, W), (W as u32, H as u32), true);
                for (i, (&d, &got)) in drawn.iter().zip(&px).enumerate() {
                    let mut c = persist(theme.ink(d), held[i], theme.persist);
                    held[i] = c;
                    if theme.scanline > 0 && (i / W) % 2 == 1 {
                        c = scale(c, 256 - theme.scanline);
                    }
                    let want = (d >> 24 << 24) | c;
                    for s in [16, 8, 0] {
                        let (g, w) = ((got >> s) & 0xFF, (want >> s) & 0xFF);
                        assert!(
                            g >= w,
                            "{} frame {frame} pixel {i} darker than its own trail",
                            look.name()
                        );
                        most = most.max(g - w);
                    }
                    differ += (got != want) as usize;
                }
                seen += W * H;
            }
        }
    }
    let share = differ as f64 / seen as f64;
    eprintln!(
        "halved trail at 4K: {:.4}% of pixels differ, by at most {most} of 255",
        share * 100.0
    );
    assert!(share < 0.01, "the halved trail changes {:.4}% of pixels", share * 100.0);
}
