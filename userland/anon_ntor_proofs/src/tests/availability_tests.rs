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

//! Whether Tor is starting, up or unavailable: the deadlines at their edges.

use crate::availability_rule::{judge, Availability, Facts, Why, COLD_DEADLINE_SECONDS};

const BEGAN: u64 = 1_000;

fn cold(now: u64, last: Option<Why>) -> Facts {
    Facts {
        began: BEGAN,
        now,
        directory: false,
        valid_until: 0,
        link_up: false,
        link_wanted_since: 0,
        last,
        outdated: false,
        down_since: 0,
    }
}

fn with_directory(now: u64, link_up: bool, wanted_since: u64) -> Facts {
    Facts {
        directory: true,
        valid_until: BEGAN + 10_800,
        link_up,
        link_wanted_since: wanted_since,
        ..cold(now, None)
    }
}

#[test]
fn a_cold_start_is_starting_until_its_deadline_and_unavailable_at_it() {
    let edge = BEGAN + COLD_DEADLINE_SECONDS;
    assert_eq!(judge(&cold(BEGAN, None)), Availability::Starting);
    assert_eq!(judge(&cold(edge - 1, Some(Why::NoAuthority))), Availability::Starting);
    assert_eq!(judge(&cold(edge, Some(Why::NoQuorum))), Availability::Unavailable(Why::NoQuorum));
    assert_eq!(
        judge(&cold(edge + 86_400, None)),
        Availability::Unavailable(Why::NoAuthority),
        "past the deadline with nothing recorded says no authority answered"
    );
}

#[path = "availability_down_tests.rs"]
mod availability_down_tests;
#[path = "availability_edge_tests.rs"]
mod availability_edge_tests;
#[path = "availability_link_tests.rs"]
mod availability_link_tests;
#[path = "availability_why_tests.rs"]
mod availability_why_tests;
