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
//! The towers' flickers change on one frame: every building quarter
//! seconds start at the same moment (city_neon building.rs), each at a
//! phase of its own. So between two quarter-second marks no flicker moves,
//! and those frames relight nothing a flicker moved; across a mark every
//! the tick moves of the building by one.

use city_neon::building::spec;

use super::neon::neon_city;

#[test]
fn every_towers_flicker_changes_on_the_same_frame() {
    let city = neon_city();
    let ids = 0..city.buildings.len();
    let ticks = |deco| {
        ids.clone().map(|id| spec(&city, id, (city.t_ms, deco), 4).state.tick).collect::<Vec<_>>()
    };
    let (mut marks, mut last) = (0, ticks(0));
    for frame in 1..=600u64 {
        let now = ticks(frame * 16);
        let moved = now.iter().zip(&last).filter(|(a, b)| a != b).count();
        assert!(
            moved == 0 || moved == now.len(),
            "frame {frame}: {moved} of {} ticks moved",
            now.len()
        );
        if moved > 0 {
            assert!(
                now.iter().zip(&last).all(|(a, b)| *a == b + 1),
                "frame {frame}: a tick moved by more than one"
            );
            marks += 1;
        }
        last = now;
    }
    assert_eq!(marks, 600 * 16 / 250, "a mark each quarter second");
    let phases: std::collections::BTreeSet<u32> = ticks(0).iter().map(|t| t % 7).collect();
    assert!(phases.len() > 1, "the buildings keep phases of their own");
}
