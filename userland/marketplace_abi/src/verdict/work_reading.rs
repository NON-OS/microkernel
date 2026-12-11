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
//! A work listing and a work order as settle READ returns them from
//! NoxWorkSettlement: listingOf thirteen words (view 80) and orderOf
//! five (view 82), read strictly, with the time they were read. A word
//! with high bytes where a narrower type sits is no reading.

use super::bond_reading::num;

/// The price model of NoxWorkSettlement for a listing sold once, outright.
pub const WORK_PAID: u8 = 1;
/// NoxWorkSettlement OrderState.Paid.
pub const ORDER_PAID: u8 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WorkListing {
    pub price_model: u8,
    pub unit: [u8; 32],
    pub price: u128,
    pub payout: [u8; 20],
    pub active: bool,
    pub read_at: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WorkOrder {
    pub listing_id: [u8; 32],
    pub buyer: [u8; 20],
    pub state: u8,
    pub price: u128,
    pub read_at: u64,
}

fn address(w: &[u8; 32]) -> Option<[u8; 20]> {
    num(w, 20)?;
    w[12..].try_into().ok()
}

fn flag(w: &[u8; 32]) -> Option<bool> {
    match num(w, 1)? {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

impl WorkListing {
    /// Entry: machineId, then Listing (kind, priceModel, unit, price,
    /// payout, contentHash, claimHash, stake, salt), active, stakeLocked,
    /// open.
    pub fn from_words(w: &[[u8; 32]], read_at: u64) -> Option<Self> {
        let [_, kind, model, unit, price, payout, _, _, _, _, active, locked, open] = w else {
            return None;
        };
        num(kind, 1)?;
        flag(locked)?;
        num(open, 4)?;
        Some(WorkListing {
            price_model: num(model, 1)? as u8,
            unit: *unit,
            price: num(price, 16)?,
            payout: address(payout)?,
            active: flag(active)?,
            read_at,
        })
    }
}

impl WorkOrder {
    /// Order: listingId, buyer, heldUntil, state, price.
    pub fn from_words(w: &[[u8; 32]], read_at: u64) -> Option<Self> {
        let [listing_id, buyer, held_until, state, price] = w else { return None };
        num(held_until, 8)?;
        Some(WorkOrder {
            listing_id: *listing_id,
            buyer: address(buyer)?,
            state: num(state, 1)? as u8,
            price: num(price, 16)?,
            read_at,
        })
    }
}
