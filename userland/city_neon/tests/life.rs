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
//! The construction drones: only a building still rising has them, they
//! circle its top, and they move on as the clock runs through the rise.

use city_neon::drones::builders;
use city_neon::gbuf::Gbuf;
use city_neon::iso::View;

fn drawn(now: u64) -> Gbuf {
    let mut g = Gbuf::new(320, 240);
    builders(&mut g, &View::centred(64, 64, (160, 150), 0), (60, 60, 40), 12, now);
    g
}

#[test]
fn a_rising_building_has_drones_that_circle_it() {
    let (a, b) = (drawn(5_000), drawn(5_400));
    assert!(a.emit.iter().any(|&e| e != 0), "the drones' lights are drawn");
    assert_ne!(a.albedo, b.albedo, "and they circle as the rise goes on");
}
