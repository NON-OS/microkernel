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
//! The ASCII look (city_neon ascii.rs): a dark cell stays empty, a bright
//! The chunks in sight (city_neon towers.rs in_sight), walked a run of one
//! key at a time, are the sorted set of the chunk of every tile the view
//! sees: the towers are placed in that order, so the frame is the frame it was.

use std::collections::BTreeSet;

use city_neon::chunks::key;
use city_neon::iso::View;
use city_neon::towers::in_sight;

#[test]
fn the_chunks_in_sight_are_those_of_every_tile_in_order() {
    for out in 0..4 {
        for (ox, oy) in [(0, 0), (1, -3), (-77, 41), (480, 270), (-1, -1), (333, -999), (7, 8)] {
            for (w, h, tall) in
                [(960, 540, 400), (960, 540, 0), (31, 17, 5), (1, 1, 0), (3840, 2160, 90)]
            {
                let view = View { ox, oy, out };
                let every: BTreeSet<_> = view.tiles(w, h, tall).map(|(x, y)| key(x, y)).collect();
                let every: Vec<_> = every.into_iter().collect();
                assert_eq!(
                    in_sight(&view, (w, h), tall),
                    every,
                    "out {out} at ({ox}, {oy}) {w}x{h}"
                );
            }
        }
    }
}
