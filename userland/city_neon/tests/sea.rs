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
//! The sea: no pixel is left as sky, wherever the view looks, and the city
//! edge towers mirror in the water beside them.

use city_neon::gbuf::{kind, Gbuf};
use city_neon::iso::View;
use city_neon::sea::sea;

#[test]
fn the_sea_reaches_every_edge_at_every_distance() {
    for out in 0..=5 {
        let mut g = Gbuf::new(96, 64);
        g.clear();
        sea(&mut g, &View::centred(-500, 300, (48, 32), out), 1234);
        assert!(g.kind.iter().all(|&k| k == kind::STREET), "out {out}");
        assert!(g.depth.windows(96 * 2).all(|w| w[0] < w[96 + 1]), "nearer down the frame");
    }
}

#[test]
fn the_sea_leaves_what_is_drawn() {
    let mut g = Gbuf::new(8, 8);
    g.clear();
    g.kind[0] = kind::LEFT;
    g.albedo[0] = 7;
    sea(&mut g, &View::centred(0, 0, (4, 4), 0), 0);
    assert_eq!((g.kind[0], g.albedo[0]), (kind::LEFT, 7));
}
