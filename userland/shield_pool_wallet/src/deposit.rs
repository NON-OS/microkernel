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

//! A public payment into the pool: the calls an account sends.

use shielded_pool_core::account::abi::pay_call;
use shielded_pool_core::keys::Address;
use shielded_pool_core::note::{is_token, Asset};
use shielded_pool_core::payment::pay;
use shielded_pool_core::pool::gross_in;
use stark8::keccak::keccak256;

use crate::{Pool, Session, Stop};

/// One call an account sends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub to: [u8; 20],
    /// The wei sent with it.
    pub value: u128,
    pub data: Vec<u8>,
}

/// A payment of an asset into a private note, as the account sends it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Deposit {
    /// For a token: the approval of exactly the amount and its fee, sent
    /// first. None for ETH.
    pub approve: Option<Call>,
    /// The `pay` call.
    pub pay: Call,
    /// What the account pays in base units of the asset: amount and fee.
    pub cost: u128,
    /// The 0.3% protocol fee inside `cost`.
    pub fee: u128,
    /// The commitment the pool queues for it: the `Pay` log that carries
    /// this word is this payment.
    pub cm: [u8; 32],
}

/// A payment of `units` of `asset`, `unit` base units each, to the private
/// address `to`, on `pool`. Refused for zero or for a value the pool refuses.
pub fn deposit(
    pool: Pool,
    to: &Address,
    asset: &Asset,
    units: u64,
    unit: u128,
) -> Result<Deposit, Stop> {
    let paid = pay(to, asset, units).map_err(|_| Stop::Amount)?;
    let cost = gross_in(units, unit).ok_or(Stop::Amount)?;
    let fee = cost.checked_sub(u128::from(units).checked_mul(unit).ok_or(Stop::Amount)?);
    let token = is_token(asset);
    let approve = token.then(|| {
        let mut data = keccak256(b"approve(address,uint256)")[..4].to_vec();
        data.extend([0u8; 12]);
        data.extend(pool.address);
        data.extend([0u8; 16]);
        data.extend(cost.to_be_bytes());
        Call { to: *asset, value: 0, data }
    });
    let value = if token { 0 } else { cost };
    let (cm, pay) = (paid.cm, Call { to: pool.address, value, data: pay_call(&paid) });
    Ok(Deposit { approve, pay, cost, fee: fee.ok_or(Stop::Amount)?, cm })
}

impl Session {
    /// A payment into a note of this account.
    pub fn deposit(&self, asset: &Asset, units: u64, unit: u128) -> Result<Deposit, Stop> {
        let (keys, _) = self.parts();
        let to = keys.address().map_err(|_| Stop::Keys)?;
        deposit(self.pool(), &to, asset, units, unit)
    }
}
