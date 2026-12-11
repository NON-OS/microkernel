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
//! The passes: bloom spreads light and only light, the wet street mirrors
//! a lit wall above it, rain is the same at the same moment, and a whole
//! frame is drawn the same from the same records.

use city_neon::bloom::bloom;
use city_neon::gbuf::{kind, Gbuf, Texel};
use city_neon::palette::*;
use city_neon::rain::rain;
use city_neon::wet::reflect;
use city_neon::Neon;
use nonos_city::City;
use nonos_eventlog::*;

#[test]
fn bloom_spreads_light_and_only_light() {
    let (w, h) = (64, 64);
    let dark = bloom(&vec![0u32; w * h], w, h);
    assert_eq!(dark.tight.at(30, 30, 2), 0);
    let mut emit = vec![0u32; w * h];
    emit[32 * w + 32] = 0x00FF_FFFF;
    emit[32 * w + 33] = 0x00FF_FFFF;
    let b = bloom(&emit, w, h);
    assert!(b.tight.at(34, 32, 2) > 0, "the halo reaches past the light");
    assert!(luma(b.tight.at(33, 32, 2)) >= luma(b.tight.at(40, 32, 2)), "and fades from it");
    assert_eq!(b.wide.at(2, 2, 4), 0, "and not to the far corner");
}

#[test]
fn the_wet_street_mirrors_a_lit_wall_above_it_in_a_streak() {
    let mut g = Gbuf::new(4, 30);
    for x in 0..4 {
        for y in 0..30 {
            let (k, emit) = match y {
                0..=9 => (kind::LEFT, if y == 7 { CYAN } else { 0 }),
                _ => (kind::STREET, 0),
            };
            g.put((x, y), 0, k, 0, Texel { albedo: 0, emit });
        }
    }
    let r = reflect(&g);
    let lit: Vec<usize> = (10..30).filter(|&y| r[y * 4 + 1] != 0).collect();
    assert!(lit.contains(&10) && lit.contains(&13), "the light by the foot trails down: {lit:?}");
    assert!(lit.iter().all(|&y| y < 20), "and ends, where the mirror reaches above it: {lit:?}");
}

#[test]
fn rain_is_the_same_at_the_same_moment() {
    let (mut a, mut b) = (vec![0xFF10_1020u32; 200 * 120], vec![0xFF10_1020u32; 200 * 120]);
    rain(&mut a, 200, 120, 5_000);
    rain(&mut b, 200, 120, 5_000);
    assert!(a == b && a.iter().any(|&p| p != 0xFF10_1020));
    let mut c = vec![0xFF10_1020u32; 200 * 120];
    rain(&mut c, 200, 120, 5_300);
    assert!(a != c, "and falls as the clock runs");
}

#[test]
fn a_frame_is_the_same_from_the_same_records() {
    let mut c = City::new();
    for (agent, path) in [(0u16, "src/a.rs"), (1, "src/b.rs"), (2, "net/c.rs")] {
        c.apply_event(
            1,
            &Event::Edit(Edit { task: 1, agent, added: 300, removed: 0, size: 900, path }),
        );
    }
    let centre = city_neon::render::plot(&c, 0);
    let (mut a, mut b) = (Neon::new(), Neon::new());
    a.render(&c, 90_000, centre, 0, 160, 120);
    b.render(&c, 90_000, centre, 0, 160, 120);
    assert!(a.out == b.out);
    let mut empty = Neon::new();
    empty.render(&City::new(), 90_000, centre, 0, 160, 120);
    assert!(a.out != empty.out, "the buildings are in it");
}
