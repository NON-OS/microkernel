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
//! A paid install on NoxWorkSettlement, bought by the meter with its own
//! key: approve the settlement for exactly the price, then buy, at the
//! the next two nonces of meter. Refused for a zero price (a zero NOX approve
//! reverts on V3_1), and, as NoGas, for fees outside the caps of the config or
//! ETH short of gas for both.

use alloc::vec::Vec;

use nonos_nox_config::{APPROVE_GAS, BUY_GAS};
use nonos_settle_proto::Gas;

use crate::error::MeterError;
use crate::fees::{covers, fees_ok};
use crate::open::{approve_data, TxRequest};

/// What the store asked to buy: a PAID listing at its listed price, which
/// the contract refuses to exceed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BuyStart {
    pub chain_id: u64,
    pub listing_id: [u8; 32],
    pub price: u128,
}

pub struct BuyPlan {
    pub approve: TxRequest,
    pub buy: TxRequest,
}

/// `nox` and `settlement` are the addresses of the config on the chain of the request.
pub fn buy_plan(
    s: &BuyStart,
    nox: &[u8; 20],
    settlement: &[u8; 20],
    g: &Gas,
) -> Result<BuyPlan, MeterError> {
    if s.price == 0 {
        return Err(MeterError::Mismatch);
    }
    fees_ok(g.max_fee_per_gas, g.max_priority_fee_per_gas)?;
    covers(g.balance, APPROVE_GAS + BUY_GAS, g.max_fee_per_gas)?;
    let next = g.tx_nonce.checked_add(1).ok_or(MeterError::Overflow)?;
    let tx = |to: &[u8; 20], nonce, gas, data: Vec<u8>| TxRequest {
        chain_id: s.chain_id,
        to: *to,
        nonce,
        max_priority_fee_per_gas: g.max_priority_fee_per_gas,
        max_fee_per_gas: g.max_fee_per_gas,
        gas,
        value: 0,
        data,
    };
    let approve = tx(nox, g.tx_nonce, APPROVE_GAS, approve_data(settlement, s.price).to_vec());
    let buy = tx(settlement, next, BUY_GAS, nonos_nox_work::buy(&s.listing_id, s.price));
    Ok(BuyPlan { approve, buy })
}
