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

//! With the desktop's Motion setting off, the City stands still: frame after
//! frame of every look, painted as paint.rs paints it, is the same once its
//! caches have filled. With motion on the same frames change, so the test can
//! tell the two apart. The agents move only when a record moves them, and no
//! record arrives here.

use nonos_toolkit::animation::set_enabled;
use nonos_toolkit::design::city_theme::CITY_THEMES;

use super::neon::neon_city;
use crate::city::deco::{advance, moving};
use crate::city::looks::{Look, Looks};

const W: u32 = 320;
const H: u32 = 180;
/// Frames painted before the first compared: the tower sprites fill a budget
/// a frame and settle within 240 (motion_heap.rs).
const WARM: u64 = 300;
/// Frames between the two compared, 960 ms of the decoration clock: the
/// neon picture steps more slowly than one frame.
const APART: u64 = 60;

/// Frame `WARM` of `look` and the one `APART` after it, with motion as
/// `on` says.
fn last_two(look: Look, on: bool) -> (Vec<u32>, Vec<u32>) {
    set_enabled(on);
    let city = neon_city();
    let mut looks = Looks::default();
    let theme = CITY_THEMES.iter().position(|t| t.persist > 0).unwrap_or(0);
    let (mut deco, mut px) = (0u64, vec![0u32; (W * H) as usize]);
    let mut first = Vec::new();
    for f in 0..=WARM + APART {
        let motion = moving(false);
        deco = advance(deco, motion);
        looks.before(theme, motion, None);
        looks.draw(look, &city, (city.t_ms, deco), (&mut px, W as usize), (W, H)).unwrap();
        looks.grade.apply(&CITY_THEMES[theme], (&mut px, W as usize), (W, H), motion);
        if f == WARM {
            first = px.clone();
        }
    }
    (first, px)
}

#[test]
fn with_motion_off_the_city_stands_still() {
    for look in [Look::Ascii, Look::Neon, Look::Model, Look::Blueprint] {
        let (a, b) = last_two(look, false);
        assert!(a == b, "{} moved with motion off", look.name());
    }
    let (a, b) = last_two(Look::Neon, true);
    assert!(a != b, "the neon city did not move with motion on");
    set_enabled(true);
}
