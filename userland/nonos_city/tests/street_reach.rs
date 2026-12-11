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
//! What the owner can reach: the nearest agent within the length of the arm and no
//! farther, and the town hall plaza, not the road past its crossing nor
//! a district away.

use nonos_city::street::reach::{at_hall, within_reach, REACH};
use nonos_city::street::stride::start;
use nonos_city::street::trig::v3;
use nonos_city::street::walk::spot;
use nonos_city::street::{plot_centre, Walker, TILE};
use nonos_city::world::layout::HALL_BLOCK;
use nonos_city::City;
use nonos_eventlog::*;

#[test]
fn the_nearest_agent_within_reach_and_none_beyond() {
    let mut c = City::new();
    for (agent, path) in [(0u16, "src/a.rs"), (1, "src/b.rs")] {
        c.apply_event(
            1,
            &Event::Edit(Edit { task: 1, agent, added: 9, removed: 0, size: 9, path }),
        );
    }
    let door = spot(&c, Some(1), 1);
    let close = Walker::new(door.plus(v3(200, 0, 300)), 0);
    assert_eq!(within_reach(&c, &close, 10_000), Some(1));
    let far = Walker::new(door.plus(v3(0, 0, REACH + 400)), 0);
    assert_eq!(within_reach(&c, &far, 10_000), None);
}

#[test]
fn the_hall_is_its_plaza_not_the_road_past_it() {
    let plaza = plot_centre(HALL_BLOCK, (3, 3)).plus(v3(0, 0, 2 * TILE));
    assert!(at_hall(&Walker::new(plaza, 0)));
    assert!(!at_hall(&start()), "the start is out on the road past the crossing");
    assert!(!at_hall(&Walker::new(plaza.plus(v3(12 * TILE, 0, 0)), 0)));
}
