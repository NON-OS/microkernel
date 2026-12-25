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

//! A machine with no link, or a link with no address: every connect Tor
//! tries is refused before it leaves, so Tor says the network is down after
//! a short wait rather than at the five-minute cold deadline, and says it
//! no longer once a connect is not refused.

use super::{cold, with_directory, BEGAN};
use crate::availability_rule::{
    down_since, judge, Availability, Facts, Why, COLD_DEADLINE_SECONDS, DOWN_SECONDS,
};

fn down(now: u64, since: u64) -> Facts {
    Facts { down_since: since, ..cold(now, Some(Why::NetworkDown)) }
}

#[test]
fn refused_for_want_of_a_link_it_is_down_after_the_short_wait() {
    let since = BEGAN + 1;
    assert_eq!(judge(&down(since, since)), Availability::Starting);
    assert_eq!(judge(&down(since + DOWN_SECONDS - 1, since)), Availability::Starting);
    let at = since + DOWN_SECONDS;
    assert!(at < BEGAN + COLD_DEADLINE_SECONDS, "well before the cold deadline");
    assert_eq!(judge(&down(at, since)), Availability::Unavailable(Why::NetworkDown));
}

#[test]
fn a_link_lost_under_a_directory_is_down_too_but_a_link_open_is_up() {
    let since = BEGAN + 600;
    let lost = Facts { down_since: since, ..with_directory(since + DOWN_SECONDS, false, since) };
    assert_eq!(judge(&lost), Availability::Unavailable(Why::NetworkDown));
    let open = Facts { link_up: true, ..lost };
    assert_eq!(judge(&open), Availability::Up, "a link open is the network up");
}

#[test]
fn the_time_it_went_down_is_kept_and_cleared_by_a_connect_not_refused() {
    assert_eq!(down_since(0, true, 40), 40);
    assert_eq!(down_since(40, true, 70), 40, "still down: since the first refusal");
    assert_eq!(down_since(40, false, 71), 0, "a connect that was not refused");
    assert_eq!(down_since(0, true, 0), 1, "0 means not down, so the start is 1");
    assert_eq!(judge(&down(BEGAN + 100, 0)), Availability::Starting);
}

/* Where the manager learns it: the directory sweep that reached no
 * authority for want of a link, and the link to the guard, either way. */
#[test]
fn the_manager_keeps_it_from_its_own_connects() {
    let sweep = include_str!("../../../capsule_net_anon/src/manager/dir_tick.rs");
    assert!(sweep.contains("let down = held == 0 && super::cold_wait::network_down();"));
    assert!(sweep.contains("state.down_since = down_since(state.down_since, down, now);"));
    let link = include_str!("../../../capsule_net_anon/src/manager/link_tick.rs");
    assert!(link.contains("state.link = Some(link);\n            state.down_since = 0;"));
    assert!(link.contains("state.down_since = down_since(state.down_since, network_down, now);"));
    let facts = include_str!("../../../capsule_net_anon/src/manager/availability.rs");
    assert!(facts.contains("down_since: state.down_since,"));
}
