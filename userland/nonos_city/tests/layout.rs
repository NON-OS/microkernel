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
//! Where things stand: the spiral visits every position once, ring by
//! ring; the plots of a block fill from its middle and stop at its last; a
//! the district of the file is its directory cut to two components.

use std::collections::HashSet;

use nonos_city::world::layout::*;

#[test]
fn the_spiral_visits_each_position_once_ring_by_ring() {
    let mut seen = HashSet::new();
    for n in 0..(21 * 21) {
        let (x, y) = spiral(n);
        assert!(seen.insert((x, y)), "{n} revisits ({x}, {y})");
        let ring = x.abs().max(y.abs()) as u32;
        let inner = if ring == 0 { 0 } else { (2 * ring - 1) * (2 * ring - 1) };
        assert!(n >= inner && n < (2 * ring + 1) * (2 * ring + 1), "{n} off its ring");
    }
}

#[test]
fn a_block_fills_from_its_middle_and_stops() {
    assert_eq!(plot(0), Some(FIRST_PLOT));
    let plots: HashSet<_> = (0..(PLOTS * PLOTS) as u32).map(|n| plot(n).unwrap()).collect();
    assert_eq!(plots.len(), (PLOTS * PLOTS) as usize);
    assert!(plots.iter().all(|(x, y)| (0..PLOTS).contains(x) && (0..PLOTS).contains(y)));
    assert_eq!(plot((PLOTS * PLOTS) as u32), None);
    assert_eq!(plot_wrapped((PLOTS * PLOTS) as u32), FIRST_PLOT);
}

#[test]
fn the_landmarks_come_before_any_district() {
    let marks = [HALL_BLOCK, PLANT_BLOCK, KERNEL_BLOCK, HARBOUR_BLOCK, AGORA_BLOCK];
    assert_eq!(marks.iter().max().map(|m| m + 1), Some(FIRST_DISTRICT));
    assert_eq!(block_origin(HALL_BLOCK), (0, 0));
}

#[test]
fn a_files_district_is_its_directory_to_two_components() {
    assert_eq!(district_of("main.rs"), "");
    assert_eq!(district_of("src/main.rs"), "src");
    assert_eq!(district_of("src/net/tcp.rs"), "src/net");
    assert_eq!(district_of("src/net/tcp/state/open.rs"), "src/net");
}
