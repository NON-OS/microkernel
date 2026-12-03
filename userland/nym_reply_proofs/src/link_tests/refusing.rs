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

//! Gateways that refuse every link, simulated at the serve loop's tick.

use super::{old_rule, LINK_MS, TEN_MINUTES, TICK_MS};
use crate::server::link_health::{LinkHealth, State, MAX_UNPROVEN};

/// Dials against a gateway that closes every link at its first send.
fn closes_every_link(span: i64) -> (u32, LinkHealth) {
    let (mut h, mut now, mut dials) = (LinkHealth::new(), 0i64, 0u32);
    while now < span {
        if h.may_dial(now) {
            dials += 1;
            h.linked(now);
            now += LINK_MS;
            h.lost(now);
        }
        now += TICK_MS;
    }
    (dials, h)
}

/// Dials against one that keeps the link open and errs on each send.
fn errs_and_never_closes(span: i64) -> (u32, LinkHealth) {
    let (mut h, mut now, mut dials, mut up) = (LinkHealth::new(), 0i64, 0u32, false);
    while now < span {
        if up && h.refused_send() {
            h.lost(now);
            up = false;
        } else if !up && h.may_dial(now) {
            dials += 1;
            h.linked(now);
            up = true;
        }
        now += TICK_MS;
    }
    (dials, h)
}

#[test]
fn a_gateway_that_closes_on_what_we_seal_is_given_up_on() {
    let (dials, h) = closes_every_link(TEN_MINUTES);
    assert!(dials <= MAX_UNPROVEN + 2, "{dials} dials in ten minutes");
    assert!(matches!(h.state(), State::Unavailable { .. }), "{:?}", h.state());
    let old = old_rule(TEN_MINUTES);
    assert_eq!(old, 316);
    assert!(dials * 50 < old, "{dials} against {old}");
}

#[test]
fn a_gateway_that_errs_on_every_send_is_given_up_on() {
    // Its link never closes: before, nothing was ever lost, and every send
    // drew another error for as long as the capsule ran.
    let (dials, h) = errs_and_never_closes(TEN_MINUTES);
    assert!(dials <= MAX_UNPROVEN + 2, "{dials} dials in ten minutes");
    assert!(matches!(h.state(), State::Unavailable { .. }), "{:?}", h.state());
}
