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
 * A work listing from the catalogue entry: what the entry sells and to
 * whom, behind which bonded machine. The price model follows the entry
 * commerce block: pay per use by voucher, escrowed delivery, sold once
 * under the Work mode, or free. The commerce of a Work sale block names the
 * listing id, so this listing must be that one. The Statement returned is unsigned: its words go
 * to the keyring typed-data entry 4, and the signature then makes the
 * List call.
 */

use nonos_marketplace_abi::{Keccak, MarketplaceEntry, PriceKind, SettleMode};
use nonos_nox_config::STATEMENT_LISTING;
use nonos_nox_work::{Listing, Statement};

use super::super::publisher::Refused;
use super::why::Why;

const FREE: u8 = 0;
const PAID: u8 = 1;
const PER_USE: u8 = 2;
const ESCROWED: u8 = 3;

/// What the listing rests on: the machine and the attestation it signs
/// under, the sealed tests or package it sells, the score it claims (zero
/// for none), the bond locked behind it, and a salt that makes its id new.
pub struct Behind {
    pub machine_id: [u8; 32],
    pub release: [u8; 32],
    pub attestation: u32,
    pub content_hash: [u8; 32],
    pub claim_hash: [u8; 32],
    pub stake: u128,
    pub salt: [u8; 32],
}

fn price_model(e: &MarketplaceEntry, mode: SettleMode) -> Result<(u8, u128), Why> {
    let price = e.price.amount_atomic;
    Ok(match (mode, e.price.kind) {
        (SettleMode::Voucher, _) => (PER_USE, price),
        (SettleMode::Escrow, _) => (ESCROWED, price),
        (SettleMode::Work, PriceKind::OneTime) if price > 0 => (PAID, price),
        (SettleMode::Free, PriceKind::Free) => (FREE, 0),
        _ => return Err(Why::Unpriced),
    })
}

/// `kind`: 1 app, 2 skill pack, 3 model pack, 4 service.
pub fn list_of(
    k: &impl Keccak,
    e: &MarketplaceEntry,
    me: &[u8; 20],
    kind: u8,
    b: &Behind,
    chain_id: u64,
    settlement: &[u8; 20],
) -> Result<(Listing, Statement), Why> {
    let c = e.commerce.as_ref().ok_or(Why::Entry(Refused::NotSold))?;
    if c.payee != *me {
        return Err(Why::Entry(Refused::NotPayee));
    }
    if !(1..=4).contains(&kind) || b.stake == 0 {
        return Err(Why::Unpriced);
    }
    let (price_model, price) = price_model(e, c.settle_mode)?;
    let listing = Listing {
        kind,
        price_model,
        unit: c.unit,
        price,
        payout: c.payee,
        content_hash: b.content_hash,
        claim_hash: b.claim_hash,
        stake: b.stake,
        salt: b.salt,
    };
    let id = listing.id(k, chain_id, settlement, &b.machine_id);
    if c.settle_mode == SettleMode::Work && c.bond_id != id {
        return Err(Why::NotItsListing);
    }
    let statement = Statement {
        machine_id: b.machine_id,
        kind: STATEMENT_LISTING,
        subject: id,
        seq: 0,
        body: listing.body(k),
        release: b.release,
        attestation: b.attestation,
    };
    Ok((listing, statement))
}
