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

//! The look of the City switch at 3836x1994, the window a 3840x2160 screen
//! leaves it: every look D steps to draws, each changes the picture, and
//! the model look holds no layer the size of the frame, so the heap never
//! needs one beside those of the grade; a step closer draws too. The model look
//! draws what `render` draws.

#[path = "../../../capsule_city/src/city/looks.rs"]
mod looks_rs;

use looks_rs::{Look, Looks};
use nonos_city::{render_with, Frame, LAYER_MAX};

use super::neon::neon_city;

const W: u32 = 3836;
const H: u32 = 1994;

#[test]
fn every_look_switch_draws_at_4k() {
    let city = neon_city();
    let at = (city.t_ms, city.t_ms);
    let mut looks = Looks::default();
    let mut px = vec![0u32; (W * H) as usize];
    let mut look = Look::Ascii;
    let mut last = Vec::new();
    for _ in 0..5 {
        let drawn = looks.draw(look, &city, at, (&mut px, W as usize), (W, H));
        assert_eq!(drawn, Ok(()), "{} did not draw", look.name());
        assert_ne!(px, last, "switching to {} left the picture as it was", look.name());
        last.clone_from(&px);
        look = look.next();
    }
    looks.zoom(true);
    let closer = looks.draw(Look::Neon, &city, at, (&mut px, W as usize), (W, H));
    assert_eq!(closer, Ok(()), "a step closer did not draw");
    assert!((W * H) as usize > LAYER_MAX, "the window is past the layer's reach");
    assert_eq!(looks.model.layer_bytes(), 0, "the model look kept a frame-sized layer");
}

#[test]
fn the_model_look_at_4k_is_what_render_draws() {
    let city = neon_city();
    let mut looks = Looks::default();
    let mut drawn = vec![0u32; (W * H) as usize];
    let model = looks.draw(Look::Model, &city, (city.t_ms, 7), (&mut drawn, W as usize), (W, H));
    assert_eq!(model, Ok(()));
    let mut want = vec![0u32; (W * H) as usize];
    let mut f = Frame::new(&mut want, W as usize, W, H).expect("a 4K frame");
    render_with(&city, city.t_ms, 7, &mut f);
    assert!(drawn == want, "the model look differs from render at 3836x1994");
}
