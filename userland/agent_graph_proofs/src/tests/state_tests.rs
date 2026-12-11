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

//! The moves of section 4, every pair of states checked against the table.

use agent_graph::state::State::{self, *};

const TABLE: &[(State, &[State])] = &[
    (Pending, &[Ready, Blocked]),
    (Ready, &[Building]),
    (Building, &[Testing, Rewound, Exhausted]),
    (Testing, &[Reviewing, Rewound, Exhausted]),
    (Reviewing, &[Merged, Rewound, Exhausted]),
    (Rewound, &[Ready, Exhausted]),
    (Merged, &[]),
    (Exhausted, &[]),
    (Blocked, &[]),
];

#[test]
fn every_move_is_the_tables() {
    for (from, to) in TABLE {
        for s in State::ALL {
            assert_eq!(from.may_move(s), to.contains(&s), "{} -> {}", from.word(), s.word());
        }
    }
    assert_eq!(TABLE.len(), State::ALL.len());
}

#[test]
fn the_final_states_are_the_ones_nothing_leaves() {
    for s in State::ALL {
        assert_eq!(s.is_final(), State::ALL.iter().all(|t| !s.may_move(*t)), "{}", s.word());
    }
}
