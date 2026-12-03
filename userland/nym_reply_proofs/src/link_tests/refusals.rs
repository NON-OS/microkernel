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

//! A gateway's errors: when they drop a link, and what that link then was.

use crate::server::link_health::{
    LinkHealth, Lost, State, MAX_REFUSALS, MAX_REFUSALS_UNPROVEN, PROVEN_MS,
};

#[test]
fn errors_drop_an_unproven_link_sooner_than_one_that_has_worked() {
    let mut h = LinkHealth::new();
    h.linked(0);
    for _ in 1..MAX_REFUSALS_UNPROVEN {
        assert!(!h.refused_send());
    }
    assert!(h.refused_send(), "an unproven link goes at the limit");
    let mut h = LinkHealth::new();
    h.linked(0);
    h.proven();
    for _ in 1..MAX_REFUSALS {
        assert!(!h.refused_send());
    }
    assert!(h.refused_send(), "a proven link goes at its own limit");
}

#[test]
fn a_reply_between_errors_starts_their_count_again() {
    let mut h = LinkHealth::new();
    h.linked(0);
    h.proven();
    for _ in 0..10 {
        for _ in 1..MAX_REFUSALS {
            assert!(!h.refused_send());
        }
        h.proven();
    }
}

#[test]
fn a_link_dropped_for_refusing_us_never_counts_as_having_worked() {
    let mut h = LinkHealth::new();
    h.linked(0);
    h.proven();
    while !h.refused_send() {}
    // However long it was up, and though it once carried a reply back.
    assert!(matches!(h.lost(PROVEN_MS * 10), Lost::Unproven { failures: 1 }));
}

#[test]
fn an_error_with_no_link_bound_drops_nothing() {
    let mut h = LinkHealth::new();
    assert!(!h.refused_send());
    assert_eq!(h.state(), State::Dialling);
}
