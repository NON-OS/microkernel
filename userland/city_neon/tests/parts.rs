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
//! The parts: the arithmetic of the palette, the projection of the view, a box
//! faces, the lettering and the letters of a sign, the floors of a building and
//! state, where lamps stand and how a brownout dims them.

use city_neon::building::{floors, spec, MOST};
use city_neon::gbuf::{kind, Gbuf, Texel};
use city_neon::glyphs::on;
use city_neon::iso::View;
use city_neon::lamps::{burn, lamp_at, BROWNOUT};
use city_neon::palette::*;
use city_neon::prism::{block, Block, Face};
use city_neon::sign::letters;
use nonos_city::City;
use nonos_eventlog::*;

#[test]
fn colours_mix_add_and_light_as_the_bible_says() {
    assert_eq!(mix(VOID, CYAN, 0), VOID);
    assert_eq!(mix(VOID, CYAN, 256), CYAN);
    assert_eq!(add(0x00F0_1010, 0x0020_2020), 0x00FF_3030);
    assert_eq!(lit(0x0080_8080, 0x00FF_0000), 0x0080_0000);
    let r = ramp(MAGENTA);
    assert!(
        luma(r.hot) > luma(r.core) && luma(r.core) > luma(r.glow) && luma(r.glow) > luma(r.spill)
    );
}

#[test]
fn the_view_is_two_to_one_and_centres_where_asked() {
    let v = View::centred(100, 40, (320, 180), 0);
    assert_eq!(v.at(100, 40, 0), (320, 180));
    assert_eq!(v.at(116, 40, 0), (336, 188), "a tile along u is 16 across and 8 down");
    assert_eq!(v.at(100, 40, 6), (320, 174), "a floor is six up");
}

#[test]
fn a_box_shows_its_top_and_two_fronts() {
    let mut g = Gbuf::new(80, 80);
    let v = View::centred(0, 0, (40, 50), 0);
    let b = Block { u0: -6, v0: -6, u1: 6, v1: 6, z0: 0, z1: 18 };
    block(&mut g, &v, b, &mut |f, _, _| {
        let c = match f {
            Face::Top => 1,
            Face::Left => 2,
            Face::Right => 3,
        };
        Texel { albedo: c, emit: 0 }
    });
    for k in [kind::TOP, kind::LEFT, kind::RIGHT] {
        assert!(g.kind.contains(&k), "face {k} drawn");
    }
    let left = g.kind.iter().position(|&k| k == kind::LEFT).unwrap() % 80;
    let right = g.kind.iter().rposition(|&k| k == kind::RIGHT).unwrap() % 80;
    assert!(left < 40 && right >= 40, "the left front left of the middle, the right right");
}

#[test]
fn signs_letter_a_files_name() {
    assert_eq!(letters("src/net/keys.rs"), (*b"keys    ", 4));
    assert_eq!(letters("a/very_long_name.rs").1, 8);
    assert!(on(b'T', 2, 0) && !on(b'T', 0, 3) && on(b't', 2, 6));
    assert!(!on(b'#', 2, 2), "a mark the lettering lacks draws nothing");
}

#[test]
fn a_building_rises_and_lights_from_its_record() {
    assert_eq!((floors(0), floors(50), floors(1_000)), (2, 7, 24));
    assert_eq!(floors(u64::MAX / 4), MOST);
    let mut c = City::new();
    c.apply_event(
        1,
        &Event::Edit(Edit {
            task: 7,
            agent: 0,
            added: 200,
            removed: 0,
            size: 900,
            path: "src/a.rs",
        }),
    );
    let young = spec(&c, 0, (1, 0), 4);
    assert!(young.state.busy && young.state.risen < young.floors);
    let grown = spec(&c, 0, (1_000_000, 0), 4);
    assert_eq!((grown.state.risen, grown.state.lit), (grown.floors, 0));
    let run = TestRun {
        task: 7,
        passed: 3,
        failed: 1,
        ignored: 0,
        duration_ms: 9,
        sealed: false,
        suite: "",
    };
    c.apply_event(2, &Event::TestRun(run));
    let tested = spec(&c, 0, (1_000_000, 0), 4);
    assert!(tested.state.failing && tested.state.lit == tested.floors * 3 / 4);
}

#[test]
fn lamps_stand_on_streets_and_flicker_in_a_brownout() {
    assert!(lamp_at(7, 2).is_some() && lamp_at(2, 7).is_some());
    assert!(lamp_at(7, 3).is_none() && lamp_at(3, 3).is_none() && lamp_at(7, 7).is_none());
    assert_eq!(burn(5, 5, BROWNOUT - 1, 0), 256);
    let dim: Vec<u32> = (0..40).map(|t| burn(5, 5, BROWNOUT, t * 120)).collect();
    assert!(dim.iter().any(|&k| k < 256) && dim.iter().any(|&k| k != dim[0]));
}
