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

//! A City frame as the capsule paints one: the look the app starts in, the
//! grade of its first art direction over it, then the HUD; checked on the
//! canvas of a 1080p, 1440p and 2160p panel at the scale the skeleton sets.

use city_screen_proofs::city::looks::{Look, Looks};
use nonos_app_skeleton::runner::chrome::{learn_display, quarters};
use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::{Bounds, Playhead};
use nonos_city::{City, Stats};
use nonos_toolkit::design::city_theme::CITY_THEMES;

use crate::city::hud::{self, Hud, Slider};
use crate::golden::check;
use crate::shot::Shot;

/// Each canvas and the scale, in quarters, the skeleton is held to set.
const CANVASES: [(u32, u32, u32); 3] = [(1920, 1080, 5), (2560, 1440, 6), (3840, 2160, 8)];

/// The look the app starts in, as `app.rs` sets it and names it on the HUD.
const LOOK: Look = Look::Ascii;

/// A frame name, the City it is drawn over, and the HUD set for it.
pub type Drawn = (&'static str, fn() -> City, fn(&mut Hud));

fn shot((w, h, quarters_held): (u32, u32, u32), city: &City, set: fn(&mut Hud)) -> Shot {
    learn_display(w, h);
    assert_eq!(quarters(), quarters_held, "the scale the skeleton sets for {w}x{h}");
    let mut px = vec![0u32; (w * h) as usize];
    let mut looks = Looks::default();
    looks.before(0, true, None);
    looks.draw(LOOK, city, (city.t_ms, 0), (&mut px, w as usize), (w, h)).expect("drawn");
    looks.grade.apply(&CITY_THEMES[0], (&mut px, w as usize), (w, h), true);
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    let bounds = Bounds { clock: city.t_ms, first: 0, end: city.t_ms };
    let slider = Slider { playhead: Playhead::Live, bounds, label: "This machine" };
    let mut hud = Hud { look: LOOK.name(), ..Hud::new() };
    set(&mut hud);
    hud::paint(&mut fb, &hud, &Stats::of(city), city, &slider, None, 0);
    let px = px.into_iter().map(|p| 0xFF00_0000 | p).collect();
    Shot { w, h, px }
}

/* One test: the scale is one setting for the process. */
#[test]
fn the_city_views_match_their_goldens_on_each_canvas() {
    for canvas in CANVASES {
        for (name, city, set) in crate::proofs::STATES.iter().chain(&crate::views::STATES) {
            check(name, &shot(canvas, &city(), *set));
        }
    }
}
