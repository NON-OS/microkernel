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

//! A made order is offered funding only while it waits for its funds, so a
//! second press after the price arrived cannot send it twice.

use nonos_payment_proto::OrderStatus;

use crate::order::fund_ask::awaits_funds;

fn status(state: u8, pending: u128) -> OrderStatus {
    OrderStatus { state, funded: 0, pending, extra: 0, plain: false }
}

#[test]
fn an_order_not_yet_read_or_empty_still_waits_for_funds() {
    assert!(awaits_funds(None));
    assert!(awaits_funds(Some(&status(0, 0))));
}

#[test]
fn nox_at_the_deposit_stops_a_second_funding() {
    assert!(!awaits_funds(Some(&status(0, 1))));
}

#[test]
fn every_state_past_unfunded_stops_funding() {
    for state in 1..=u8::MAX {
        assert!(!awaits_funds(Some(&status(state, 0))), "state {state}");
    }
}
