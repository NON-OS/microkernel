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

//! A commit is shown from the pin only when every fact is for it: any one
//! against it, in any combination, leaves the commit to the copy.

use crate::wayland_pinned::{pinned, Facts};

const ALL: Facts = Facts {
    on: true,
    layered: false,
    owes: false,
    same_shape: true,
    chrome_current: true,
    plain: true,
    pinnable: true,
    paced: false,
};

#[test]
fn a_window_as_it_is_with_a_buffer_a_pin_holds_is_shown_from_the_pin() {
    assert!(pinned(&ALL));
}

#[test]
fn any_fact_against_it_leaves_the_commit_to_the_copy() {
    let against = [
        Facts { on: false, ..ALL },
        Facts { layered: true, ..ALL },
        Facts { owes: true, ..ALL },
        Facts { same_shape: false, ..ALL },
        Facts { chrome_current: false, ..ALL },
        Facts { plain: false, ..ALL },
        Facts { pinnable: false, ..ALL },
        Facts { paced: true, ..ALL },
    ];
    for f in against {
        assert!(!pinned(&f), "{f:?}");
    }
}

#[test]
fn every_combination_but_one_is_copied() {
    for bits in 0u32..256 {
        let b = |i: u32| bits & (1 << i) != 0;
        let f = Facts {
            on: b(0),
            layered: !b(1),
            owes: !b(2),
            same_shape: b(3),
            chrome_current: b(4),
            plain: b(5),
            pinnable: b(6),
            paced: !b(7),
        };
        assert_eq!(pinned(&f), bits == 255, "{f:?}");
    }
}
