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

//! What counts as a link that worked.

use super::TICK_MS;
use crate::server::link_health::{LinkHealth, Lost, MAX_UNPROVEN, PROVEN_MS};

#[test]
fn a_link_that_carried_a_reply_back_is_a_loss_not_a_refusal() {
    let mut h = LinkHealth::new();
    for i in 0..100 {
        let now = i * 10_000;
        assert!(h.may_dial(now), "dial {i}");
        h.linked(now);
        h.proven();
        assert_eq!(h.lost(now + 5), Lost::Worked);
    }
}

#[test]
fn a_link_that_stayed_up_long_enough_counts_as_having_worked() {
    let mut h = LinkHealth::new();
    for i in 0..(MAX_UNPROVEN as i64 * 3) {
        let now = i * (PROVEN_MS + 1_000);
        assert!(h.may_dial(now));
        h.linked(now);
        assert_eq!(h.lost(now + PROVEN_MS), Lost::Worked);
    }
    // A millisecond short of it is a failure.
    h.linked(0);
    assert!(matches!(h.lost(PROVEN_MS - 1), Lost::Unproven { failures: 1 }));
}

#[test]
fn a_second_report_of_one_loss_is_not_a_second_failure() {
    let mut h = LinkHealth::new();
    h.linked(0);
    assert_eq!(h.lost(1), Lost::Unproven { failures: 1 });
    assert_eq!(h.lost(2), Lost::Unproven { failures: 1 });
}

#[test]
fn refused_dials_count_toward_unavailable_too() {
    let (mut h, mut now, mut refused) = (LinkHealth::new(), 0i64, 0);
    loop {
        if h.may_dial(now) {
            refused += 1;
            if h.refused(now).is_some() {
                break;
            }
        }
        now += TICK_MS;
        assert!(now < 3_600_000, "never unavailable");
    }
    assert_eq!(refused, MAX_UNPROVEN);
    assert!(!h.may_dial(now + TICK_MS));
}
