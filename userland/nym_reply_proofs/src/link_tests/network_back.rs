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

//! A network that comes back after the lease was lost.

use super::TICK_MS;
use crate::server::link_health::{LinkHealth, State, COOLDOWN_MS, MAX_UNPROVEN};

/// Dials refused until the mixnet is unavailable, as they all are while
/// there is no network: the end of the cooldown.
fn refused_until_unavailable(h: &mut LinkHealth, now: &mut i64) -> i64 {
    loop {
        if h.may_dial(*now) {
            if let Some(until) = h.refused(*now) {
                return until;
            }
        }
        *now += TICK_MS;
    }
}

/*
 * A lost lease fails every dial, and five failures in a row made the mixnet
 * unavailable for five minutes. When the lease came back, nothing was dialled
 * until those five minutes ran out: the failures were the network's, not the
 * gateway's.
 */
#[test]
fn a_lease_that_comes_back_ends_the_cooldown_its_absence_began() {
    let (mut h, mut now) = (LinkHealth::new(), 0i64);
    let until = refused_until_unavailable(&mut h, &mut now);
    assert_eq!(until - now, COOLDOWN_MS);
    now += TICK_MS;
    h.network_back();
    assert!(h.may_dial(now), "dial again as soon as the network is back");
    for _ in 1..MAX_UNPROVEN {
        assert_eq!(h.refused(now), None, "the count starts over");
        now += TICK_MS;
        while !h.may_dial(now) {
            now += TICK_MS;
        }
    }
}

#[test]
fn a_bound_link_is_kept_when_the_lease_is_renewed() {
    let mut h = LinkHealth::new();
    assert!(h.may_dial(0));
    h.linked(0);
    h.network_back();
    assert!(matches!(h.state(), State::Linked { since: 0, .. }));
}
