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
//! Scale: the view stands back by halves and still centres where asked and
//! visits every tile in sight; the chunks of the world hold every building on
//! its block, lay ground only where the city stands with the street round
//! it, and are rebuilt when the city grows.

use city_neon::chunks::{key, Chunks};
use city_neon::iso::{View, TILE};
use nonos_city::world::layout::block_origin;
use nonos_city::City;
use nonos_eventlog::*;

#[test]
fn standing_back_halves_the_picture_and_keeps_the_middle() {
    for out in 0..4 {
        let v = View::centred(300, 100, (160, 90), out);
        assert_eq!(v.at(300, 100, 0), (160, 90));
        assert_eq!(v.at(300 + 16 * (1 << out), 100, 0), (176, 98), "a step out halves a tile");
    }
}

#[test]
fn every_tile_in_sight_is_visited() {
    for out in [0, 2] {
        let v = View::centred(500, 200, (100, 60), out);
        let tiles: Vec<(i64, i64)> = v.tiles(200, 120, 0).collect();
        for (x, y) in [(0, 0), (199, 0), (0, 119), (199, 119), (100, 60)] {
            let seen = tiles.iter().any(|&(tx, ty)| {
                (0..TILE).step_by(4).any(|a| {
                    (0..TILE).step_by(4).any(|b| v.at(tx * TILE + a, ty * TILE + b, 0) == (x, y))
                })
            });
            let near = tiles.iter().any(|&(tx, ty)| {
                let (px, py) = v.at(tx * TILE + TILE / 2, ty * TILE + TILE / 2, 0);
                (px - x).abs() <= 16 && (py - y).abs() <= 8
            });
            assert!(seen || near, "pixel ({x}, {y}) at {out} out has its tile");
        }
    }
}

fn city() -> City {
    let mut c = City::new();
    for (agent, path) in [(0u16, "src/a.rs"), (1, "src/b.rs"), (2, "net/c.rs")] {
        c.apply_event(
            1,
            &Event::Edit(Edit { task: 1, agent, added: 30, removed: 0, size: 9, path }),
        );
    }
    c
}

#[test]
fn chunks_hold_their_buildings_and_lay_ground_only_where_the_city_is() {
    let c = city();
    let mut ch = Chunks::default();
    ch.update(&c);
    let all: usize = ch.buildings.values().map(|v| v.len()).sum();
    assert_eq!(all, 3);
    let (bx, by) = block_origin(c.districts[0].block);
    let k = key(bx as i64, by as i64);
    assert_eq!(ch.buildings[&k].len(), 2, "src's two files on src's block");
    assert!(ch.ground(bx as i64 + 3, by as i64 + 3));
    assert!(ch.ground(bx as i64 - 1, by as i64 + 3), "the street on its west side");
    assert!(!ch.ground(bx as i64 + 400, by as i64), "nothing far from the city");
    let mut grown = c.clone();
    grown.apply_event(
        2,
        &Event::Edit(Edit { task: 1, agent: 0, added: 3, removed: 0, size: 9, path: "src/d.rs" }),
    );
    ch.update(&grown);
    assert_eq!(
        ch.buildings.values().map(|v| v.len()).sum::<usize>(),
        4,
        "rebuilt as the city grows"
    );
}
