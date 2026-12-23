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

//! A network fee beside what it moves: said in plain words once it is more
//! than a tenth of the amount, on the form already and on the review. An
//! ETH amount alone can be held to it, as the wallet reads no price. Pure.

use alloc::format;
use alloc::string::String;

use super::gas::{gas_limit, PLAIN_GAS};

/// The gas a transfer of the pool takes with its first writes, and a pay
/// into it, both measured by the pool's own tests at the release in use.
pub const POOL_SPEND_GAS: u64 = 3_529_811;
pub const POOL_PAY_GAS: u64 = 176_556;
/// A token's transfer to an account that held none of it, near enough.
pub const TOKEN_GAS: u64 = 54_000;

/// The most a call estimated at `estimate` gas can cost, near enough for a
/// form, at a gas price of `price` now: the cap a review offers is at most
/// twice the price.
pub fn about(estimate: u64, price: u64) -> u128 {
    let gas = gas_limit(estimate, estimate == PLAIN_GAS);
    u128::from(gas).saturating_mul(u128::from(price)).saturating_mul(2)
}

/// What to say of a fee of at most `fee` on `amount`, both in wei; None at
/// a tenth or less, or with no amount to hold it to.
pub fn dear(fee: u128, amount: u128) -> Option<String> {
    if amount == 0 || fee.saturating_mul(10) <= amount {
        return None;
    }
    let tenths = fee.saturating_mul(10).div_ceil(amount);
    Some(match tenths {
        0..=9 => format!("The network fee can be {}% of what you send.", percent(fee, amount)),
        10..=19 => String::from("The network fee can be as much as you send, or more."),
        n if n > 10_000 => {
            String::from("The network fee can be more than 1,000 times what you send.")
        }
        n => format!("The network fee can be {} times what you send.", (n + 5) / 10),
    })
}

fn percent(fee: u128, amount: u128) -> u128 {
    fee.saturating_mul(100).div_ceil(amount)
}
