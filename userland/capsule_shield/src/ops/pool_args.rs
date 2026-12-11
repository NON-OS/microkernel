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

//! The fields of a pool op, read strictly.

use shield_pool_wallet::Gas;
use shield_wire::unhex;

/// A 0x address of 20 bytes: an account, or an asset (zero is ETH).
pub(super) fn account(text: &str, what: &str) -> Result<[u8; 20], String> {
    unhex(text)
        .and_then(|b| <[u8; 20]>::try_from(b).ok())
        .ok_or_else(|| format!("{what} is a 0x address of 20 bytes."))
}

/// A whole number of units of the pool, above zero.
pub(super) fn units(text: &str) -> Result<u64, String> {
    match text.parse::<u64>() {
        Ok(n) if n > 0 => Ok(n),
        _ => Err(String::from("The amount is a whole number of units above zero.")),
    }
}

/// The fee caps of an operation, in wei a gas, with the limits of a
/// withdrawal.
pub(super) fn caps(max_fee: &str, max_priority_fee: &str) -> Result<Gas, String> {
    match (max_fee.parse::<u128>(), max_priority_fee.parse::<u128>()) {
        (Ok(fee), Ok(tip)) if fee > 0 && tip <= fee => Ok(Gas::withdrawal(fee, tip)),
        _ => Err(String::from("The fee caps are wei a gas, the tip at most the fee.")),
    }
}
