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
//! Units of the pool as an amount: cut, never rounded up, a dash while the
//! unit is unknown, and the pending part named only when there is one.

use crate::shield::pool_amount::{line, shown, UNREAD};
use crate::shield::pool_view::Holding;

const GWEI_1000: u128 = 1_000_000_000_000;

fn holding(spendable: u64, pending: u64, unit: Option<u128>) -> Holding {
    Holding { asset: [0; 20], spendable, pending, notes: 1, unit }
}

#[test]
fn units_are_shown_as_a_decimal_of_the_asset() {
    assert_eq!(shown(5_000, GWEI_1000, 18, 4).as_deref(), Some("0.0050"));
    assert_eq!(shown(1_500_000, GWEI_1000, 18, 4).as_deref(), Some("1.5000"));
    assert_eq!(shown(25_000, 1_000, 6, 2).as_deref(), Some("25.00"));
    assert_eq!(shown(7, 1, 0, 2).as_deref(), Some("7"));
}

#[test]
fn an_amount_is_cut_and_never_rounded_up() {
    assert_eq!(shown(99, GWEI_1000, 18, 4).as_deref(), Some("0.0000"));
    assert_eq!(shown(1_999_999, GWEI_1000, 18, 4).as_deref(), Some("1.9999"));
    assert_eq!(shown(u64::MAX, u128::MAX, 18, 4), None);
}

#[test]
fn a_line_names_what_is_pending_only_when_there_is_some() {
    assert_eq!(line(&holding(5_000, 0, Some(GWEI_1000)), 18, 4), "0.0050");
    assert_eq!(line(&holding(5_000, 1_200, Some(GWEI_1000)), 18, 4), "0.0050 (+0.0012 pending)");
    assert_eq!(line(&holding(5_000, 1_200, None), 18, 4), UNREAD);
    assert_eq!(line(&holding(u64::MAX, 0, Some(u128::MAX)), 18, 4), UNREAD);
}
