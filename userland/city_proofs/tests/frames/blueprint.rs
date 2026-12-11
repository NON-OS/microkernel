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
//! The Blueprint look over the recorded 16-agent city: every building
//! state draws in its own colour, red only for what fails, and the same records
//! draw the same frame.

use nonos_city::render::blueprint::{draw, state_of, State};
use nonos_city::render::iso::Camera;
use nonos_city::{City, Frame};

use city_proofs::{replay, TERMINAL16};

use super::png;

const NEON: [u32; 4] = [0xFFFF_3048, 0xFFFF_2BD6, 0xFF2C_F2FF, 0xFF45_507A];

fn shot(city: &City, w: u32, h: u32) -> Vec<u32> {
    let mut px = vec![0u32; (w * h) as usize];
    let blocks = city.next_block.max(nonos_city::world::layout::FIRST_DISTRICT);
    let cam = Camera::fit(blocks, w as i32, h as i32);
    let mut f = Frame::new(&mut px, w as usize, w, h).expect("a frame");
    draw(city, city.t_ms, &mut f, &cam);
    px
}

#[test]
fn each_state_draws_in_its_colour_and_the_frame_repeats() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    for (w, h) in [(1920u32, 1080u32), (3840, 2160)] {
        let px = shot(&city, w, h);
        assert_eq!(px, shot(&city, w, h), "{w}x{h}: the same records drew another frame");
        let states: Vec<State> =
            (0..city.buildings.len()).map(|id| state_of(&city, id, city.t_ms)).collect();
        for (s, c) in
            [State::Failing, State::Working, State::Passing, State::Untested].iter().zip(NEON)
        {
            if states.contains(s) {
                assert!(px.contains(&c), "{w}x{h}: {s:?} is not drawn");
            }
        }
        // Red is for failures and refusals alone.
        let red = states.contains(&State::Failing) || !city.sparks.is_empty();
        assert_eq!(px.contains(&NEON[0]), red, "{w}x{h}: red with nothing failing");
        png::save(&format!("city_blueprint_{w}x{h}"), &px, w);
    }
}
