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

/*
 * What the wallet makes of a purchase the store names (B8, v1.4.36-38):
 * an escrow order, a voucher channel, or a work sale bought outright. The store gives names only; the
 * terms are those of the market: The block of OP_GET_COMMERCE, trusted by publisher
 * and payee, and the escrow fields of the release. INSTALL_READY must pass
 * every gate but the package, the bond included; a work sale may fail
 * the bond gate only as NotBought, which buying it ends.
 */

use nonos_market_proto::{BondCode, Commerce, Readiness, ReleaseEscrow};
use nonos_marketplace_abi::{commerce_from_bytes, SettleMode};

use super::buy::Buy;
use super::escrowed::escrowed;
use super::voucher::Voucher;
use super::work::WorkBuy;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Named {
    Escrow(Buy),
    Voucher(Voucher),
    Work(WorkBuy),
}

/// The package gate of INSTALL_READY: the one an escrowed package may fail
/// until it is bought.
const PACKAGE_GATE: usize = 1;
/// The bond gate of INSTALL_READY, which a work sale fails until it is bought.
const BOND_GATE: usize = 10;

pub fn read_named(
    chain_id: u64,
    c: &Commerce,
    e: &ReleaseEscrow,
    r: &Readiness,
) -> Result<Named, &'static str> {
    if !c.trusted() {
        return Err("Its publisher and payee do not both stand behind this price.");
    }
    if c.chain_id != chain_id {
        return Err("The market sells this release on another chain.");
    }
    let block = commerce_from_bytes(&c.block).map_err(|_| "Its commerce block does not read.")?;
    let work = block.settle_mode == SettleMode::Work;
    if work && r.bond.passes() {
        return Err("This machine has bought it already: install it from the store.");
    }
    let unbought = work && r.bond == BondCode::NotBought;
    let excused = |i: usize| i == PACKAGE_GATE || (unbought && i == BOND_GATE);
    let others = r.gates.iter().enumerate().all(|(i, ok)| *ok || excused(i));
    if !others || !(r.bond.passes() || unbought) {
        return Err("The market does not pass this release here; the store says why.");
    }
    let (listing_id, payee) = (c.listing_id, block.payee);
    match block.settle_mode {
        SettleMode::Free => Err("This release is free: there is nothing to buy."),
        SettleMode::Voucher => {
            let (unit, unit_price, min_charge) = (block.unit, block.unit_price, block.min_charge);
            let v = Voucher { chain_id, payee, listing_id, unit, unit_price, min_charge };
            Ok(Named::Voucher(v))
        }
        SettleMode::Escrow => escrowed(chain_id, c, &block, e).map(Named::Escrow),
        SettleMode::Work => {
            let (listing_id, price) = (block.bond_id, block.unit_price);
            Ok(Named::Work(WorkBuy { chain_id, payee, listing_id, price }))
        }
    }
}
