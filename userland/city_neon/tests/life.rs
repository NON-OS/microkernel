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
//! Life in the streets: movers keep to their lanes and move with the clock
//! alone, cars carry their light ahead of them, drones and walkers are
//! drawn on the blocks in sight, and a rising building has its
//! construction drones.

use city_neon::drones::{builders, drones, walkers};
use city_neon::gbuf::Gbuf;
use city_neon::iso::View;
use city_neon::lanes::{lanes, pavements, place};
use city_neon::traffic::traffic;

#[test]
fn lanes_run_straight_both_ways_and_movers_follow_the_clock() {
    let ls = lanes((2, 3), 3);
    assert_eq!(ls.len(), 4);
    assert!(ls.iter().any(|l| l.back) && ls.iter().any(|l| !l.back));
    for l in &ls {
        let (a, b) = (l.at(0), l.at(40));
        assert!(a.0 == b.0 || a.1 == b.1, "a lane runs along one axis");
        assert_eq!(l.at(l.len + 5), l.at(5), "and comes round again");
    }
    let l = &ls[0];
    assert_eq!(place(l, 1, 9, 40, 1_000) - place(l, 1, 9, 40, 0), 40, "forty units in a second");
    assert_eq!(pavements((0, 0)).len(), 2);
}

fn lit(draw: impl Fn(&mut Gbuf, &View)) -> usize {
    let mut g = Gbuf::new(320, 240);
    draw(&mut g, &View::centred(64, 64, (160, 150), 0));
    g.albedo.iter().filter(|&&a| a != 0).count() + g.emit.iter().filter(|&&e| e != 0).count()
}

#[test]
fn traffic_drones_walkers_and_builders_are_drawn() {
    let blocks = [(0, 0), (1, 0), (0, 1)];
    assert!(lit(|g, v| traffic(g, v, &blocks, 5_000)) > 0);
    assert!(lit(|g, v| drones(g, v, &blocks, 5_000)) > 0);
    assert!(lit(|g, v| walkers(g, v, &blocks, 5_000)) > 0);
    assert!(lit(|g, v| builders(g, v, (60, 60, 40), 12, 5_000)) > 0);
    let a = lit(|g, v| traffic(g, v, &blocks, 5_000));
    let mut g1 = Gbuf::new(320, 240);
    let mut g2 = Gbuf::new(320, 240);
    let v = View::centred(64, 64, (160, 150), 0);
    traffic(&mut g1, &v, &blocks, 5_000);
    traffic(&mut g2, &v, &blocks, 6_000);
    assert!(a > 0 && g1.albedo != g2.albedo, "and the cars move");
}
