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

//! A fee is said to be high from just above a tenth of the amount, in the
//! figure a person can check, and never where there is nothing to compare.

use crate::wallet::send::dear::{about, dear, POOL_SPEND_GAS};

const ETH: u128 = 1_000_000_000_000_000_000;

#[test]
fn a_fee_is_said_from_just_above_a_tenth_and_not_at_it() {
    assert_eq!(dear(ETH / 10, ETH), None);
    assert_eq!(dear(0, ETH), None);
    assert_eq!(dear(ETH, 0), None, "a token has no ETH to hold it to");
    let words = |fee, amount| dear(fee, amount).expect("said");
    assert_eq!(words(ETH / 10 + 1, ETH), "The network fee can be 11% of what you send.");
    assert_eq!(words(ETH * 9 / 10, ETH), "The network fee can be 90% of what you send.");
    assert_eq!(words(ETH * 99 / 100, ETH), "The network fee can be as much as you send, or more.");
    /* The payment of 0.003 ETH whose review showed 0.0123 ETH of fee. */
    let small = words(12_300_000_000_000_000, 3_000_000_000_000_000);
    assert_eq!(small, "The network fee can be 4 times what you send.");
    assert_eq!(words(u128::MAX, 1), "The network fee can be more than 1,000 times what you send.");
}

#[test]
fn a_form_says_no_less_than_the_review_can_come_to() {
    let gwei = 1_000_000_000u64;
    assert_eq!(about(21_000, gwei), 21_000 * 2 * u128::from(gwei), "a plain payment has no margin");
    /* The review caps gas at the estimate and a fifth, at twice the price. */
    assert_eq!(about(POOL_SPEND_GAS, gwei), 4_235_773 * 2 * u128::from(gwei));
}
