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
//! A discovery pass binds the first candidate, in order of preference,
//! whose link is up. Once it has bound a wired port, every later pass
//! still looks at the WiFi links first, so a WiFi link that comes up is
//! taken; a pass that ran out of probes resumes past the last one.

use crate::sweep::{sweep, Look};

const WIFI: usize = 0;
const WIRED: usize = 1;
const MOST: usize = 2;

/// A pass over a WiFi link and a wired one, each up or not.
fn pass(
    start: usize,
    wifi_up: bool,
    wired_up: bool,
    looked: &mut Vec<usize>,
) -> (Option<usize>, usize) {
    sweep(2, start, MOST, |idx| {
        looked.push(idx);
        Look::Probed { up: if idx == WIFI { wifi_up } else { wired_up } }
    })
}

#[test]
fn a_wifi_link_that_comes_up_is_taken_over_the_bound_wired_port() {
    let mut looked = Vec::new();
    let (bound, next) = pass(0, false, true, &mut looked);
    assert_eq!(bound, Some(WIRED));
    let (bound, _) = pass(next, false, true, &mut looked);
    assert_eq!(bound, Some(WIRED), "the wired port still has carrier");
    let (bound, _) = pass(next, true, true, &mut looked);
    assert_eq!(bound, Some(WIFI), "the WiFi link is looked at first on every pass");
}

#[test]
fn a_pass_out_of_probes_resumes_past_the_last_and_a_bare_pass_starts_over() {
    let all_down = |idx: usize| if idx == 1 { Look::Absent } else { Look::Probed { up: false } };
    assert_eq!(sweep(5, 0, MOST, all_down), (None, 3), "probed 0 and 2, the absent 1 is no probe");
    assert_eq!(
        sweep(5, 3, MOST, all_down),
        (None, 0),
        "3 and 4 were probed: the next starts at the top"
    );
    assert_eq!(sweep(3, 0, MOST, |_| Look::Absent), (None, 0));
    assert_eq!(sweep(0, 0, MOST, |_| Look::Probed { up: true }), (None, 0));
}

#[test]
fn the_first_link_up_in_order_from_the_start_is_bound() {
    let up = |idx: usize| Look::Probed { up: idx == 3 };
    assert_eq!(sweep(5, 3, MOST, up), (Some(3), 0));
    assert_eq!(sweep(5, 4, 9, up), (Some(3), 0));
}
