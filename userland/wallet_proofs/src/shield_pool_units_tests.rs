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
//! A typed amount as units of the pool: the unit of ETH, of an 18 decimal
//! token and of USDC, exact conversion, and every amount that is not a
//! whole number of units refused.

use crate::shield::pool_units::{
    base_units, unit_for, units_of, NOT_AN_AMOUNT, TOO_FINE, TOO_LARGE,
};

#[test]
fn the_unit_follows_the_decimals_as_the_pool_fixes_it() {
    assert_eq!(unit_for(18), 1_000_000_000);
    assert_eq!(unit_for(12), 1_000);
    assert_eq!(unit_for(8), 1_000);
    assert_eq!(unit_for(6), 1_000);
}

#[test]
fn an_amount_is_its_units_and_its_base_units() {
    assert_eq!(units_of("0.005", 18), Ok((5_000_000, 5_000_000_000_000_000)));
    assert_eq!(units_of("1", 18), Ok((1_000_000_000, 1_000_000_000_000_000_000)));
    assert_eq!(units_of(".5", 18), Ok((500_000_000, 500_000_000_000_000_000)));
    assert_eq!(units_of("25", 6), Ok((25_000, 25_000_000)));
    assert_eq!(units_of("0.001", 6), Ok((1, 1_000)));
    assert_eq!(base_units("12.", 6), Ok(12_000_000));
}

#[test]
fn an_amount_finer_than_a_unit_is_refused_and_not_rounded() {
    assert_eq!(units_of("0.0000000001", 18), Err(TOO_FINE));
    assert_eq!(units_of("0.0001", 6), Err(TOO_FINE));
    assert_eq!(units_of("0.0000001", 6), Err(TOO_FINE));
    assert_eq!(units_of("1.0000000000000000001", 18), Err(TOO_FINE));
}

#[test]
fn nothing_zero_garbled_or_too_large_is_an_amount() {
    for bad in ["", ".", "0", "0.0", "1.2.3", "-1", "1e3", " 1", "0x10", "one"] {
        assert_eq!(units_of(bad, 18), Err(NOT_AN_AMOUNT), "{bad}");
    }
    assert_eq!(units_of("2305843010", 18), Err(TOO_LARGE));
    assert_eq!(units_of("2305843009", 18).map(|(u, _)| u), Ok(2_305_843_009_000_000_000));
    assert_eq!(units_of("340282366920938463463374607431768211455", 18), Err(TOO_LARGE));
}
