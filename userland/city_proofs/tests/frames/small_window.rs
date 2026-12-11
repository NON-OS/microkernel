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
//! Every look draws in a small window: a window shrunk to a corner of the
//! screen draws each building small, a wall too narrow for the crack that
//! failing tests put down it, which drew none instead of aborting the City.

use crate::city::looks::{Look, Looks};

use super::neon::neon_city;

#[test]
fn every_look_draws_in_a_small_window() {
    let city = neon_city();
    for (w, h) in [(320u32, 180u32), (160, 90), (96, 54)] {
        let mut looks = Looks::default();
        let mut px = vec![0u32; (w * h) as usize];
        let mut look = Look::Ascii;
        for _ in 0..4 {
            let drawn = looks.draw(look, &city, (city.t_ms, 16), (&mut px, w as usize), (w, h));
            assert_eq!(drawn, Ok(()), "{} at {w}x{h}", look.name());
            look = look.next();
        }
    }
}
