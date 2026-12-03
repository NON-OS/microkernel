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

//! How long a failing link waits, and the unavailable spell.

use super::TICK_MS;
use crate::server::link_health::{LinkHealth, Lost, COOLDOWN_MS, MAX_BACKOFF, MAX_UNPROVEN};

#[test]
fn the_wait_doubles_between_failures_and_never_passes_its_ceiling() {
    let (mut h, mut now, mut waits) = (LinkHealth::new(), 0i64, Vec::new());
    assert!(h.may_dial(now));
    for _ in 1..MAX_UNPROVEN {
        h.linked(now);
        assert!(matches!(h.lost(now + 1), Lost::Unproven { .. }));
        now += TICK_MS;
        let mut skipped = 0;
        while !h.may_dial(now) {
            skipped += 1;
            now += TICK_MS;
        }
        waits.push(skipped);
    }
    assert_eq!(waits, [1, 2, 4, 8].map(|w: usize| w.min(MAX_BACKOFF)));
}

#[test]
fn unavailable_dials_nothing_until_the_cooldown_ends_then_tries_once() {
    let (mut h, mut now, mut gone) = (LinkHealth::new(), 0i64, None);
    while gone.is_none() {
        if h.may_dial(now) {
            h.linked(now);
            if let Lost::Unavailable { until } = h.lost(now + 1) {
                gone = Some((now + 1, until));
            }
        }
        now += TICK_MS;
    }
    let (at, until) = gone.unwrap();
    assert_eq!(until - at, COOLDOWN_MS);
    while now < until {
        assert!(!h.may_dial(now), "dialled at {now}, unavailable until {until}");
        now += TICK_MS;
    }
    assert!(h.may_dial(now), "one more try once the cooldown ends");
    h.linked(now);
    assert!(matches!(h.lost(now + 1), Lost::Unavailable { .. }), "one failure is enough again");
}
