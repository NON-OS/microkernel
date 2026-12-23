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

//! The most a signature can cost, as a review pins it: the amount and the
//! network fee in one figure when both are ETH, else each in its own coin.

use alloc::format;
use alloc::string::String;

use crate::wallet::send::exact::exact_text;
use crate::wallet::send::{asset_name, decimals, fee_text, ASSET_ETH};

/// `amount` of a coin named `coin` of `dp` decimals, `eth` when it is ETH,
/// with a fee of up to `fee` wei.
pub fn figure(coin: &str, eth: bool, dp: u32, amount: u128, fee: u128) -> String {
    match (eth, amount) {
        (true, _) => format!("{}, fee included", fee_text(amount.saturating_add(fee))),
        (_, 0) => format!("{}, all of it fee", fee_text(fee)),
        _ => format!("{} {coin} and {} of fee", exact_text(amount, dp), fee_text(fee)),
    }
}

/// The same for `asset`, named `coin` where the pool names it.
pub fn named(asset: u8, coin: &str, amount: u128, fee: u128) -> String {
    figure(coin, asset == ASSET_ETH, decimals(asset), amount, fee)
}

/// The same for an asset of the public side.
pub fn most(asset: u8, amount: u128, fee: u128) -> String {
    named(asset, asset_name(asset), amount, fee)
}
