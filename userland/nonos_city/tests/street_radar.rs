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
//! The radar: what is ahead of the owner shows above its middle and what is
//! to their right to the right, it turns as they turn, it keeps only what
//! lies within its radius, agents come last to be drawn on top, and north
//! is on its rim.

use nonos_city::street::radar::{north, place, radar, Blip, SCALE};
use nonos_city::street::trig::{v3, TURN};
use nonos_city::street::Walker;
use nonos_city::City;
use nonos_eventlog::*;

#[test]
fn ahead_is_up_and_right_is_right_and_it_turns_with_the_owner() {
    let south = Walker::new(v3(0, 0, 0), 0);
    assert_eq!(place(&south, v3(0, 0, 10 * SCALE)), (0, -10), "ahead is up");
    assert_eq!(place(&south, v3(-10 * SCALE, 0, 0)), (10, 0), "facing south, west is right");
    let east = Walker::new(v3(0, 0, 0), TURN / 4);
    assert_eq!(place(&east, v3(10 * SCALE, 0, 0)), (0, -10), "a quarter turn and east is ahead");
    assert_eq!(north(&south, 80), (0, 80), "facing south, north is behind");
    assert_eq!(north(&Walker::new(v3(0, 0, 0), TURN / 2), 80), (0, -80));
}

#[test]
fn it_keeps_what_is_within_its_radius_with_the_agents_last() {
    let mut c = City::new();
    for (agent, path) in [(0u16, "src/a.rs"), (1, "src/b.rs"), (2, "lib/c.rs")] {
        c.apply_event(
            1,
            &Event::Edit(Edit { task: 1, agent, added: 9, removed: 0, size: 9, path }),
        );
    }
    let owner = Walker::new(nonos_city::street::building_base(&c, 0).0, 0);
    let dots = radar(&c, &owner, 10_000, 1000);
    let towers = dots.iter().filter(|d| matches!(d.blip, Blip::Tower { .. })).count();
    assert_eq!(towers, 3);
    let first_agent = dots.iter().position(|d| matches!(d.blip, Blip::Agent { .. }));
    assert_eq!(first_agent, Some(dots.len() - 3), "the three agents are the last dots");
    assert!(dots.iter().all(|d| d.x * d.x + d.y * d.y <= 1000 * 1000));
    let close = radar(&c, &owner, 10_000, 2);
    assert!(
        close.iter().all(|d| d.x * d.x + d.y * d.y <= 4),
        "a small radar keeps only what is near"
    );
    assert!(close.len() < dots.len());
}
