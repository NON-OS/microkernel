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
//! The CONFIRM of the buy: settle PURCHASED for the buy transaction, kept only
//! when it is the purchase this meter asked for, paid and not held.

use nonos_payment_proto::BuyStart;
use nonos_settle_proto::Purchased;

use crate::error::MeterError;

/// A paid install the chain recorded for this meter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bought {
    pub order_id: [u8; 32],
    pub listing_id: [u8; 32],
    pub price: u128,
}

/// The purchase, if the buyer of `ev` is `meter`, its listing and price are
/// those of the request, and it was paid outright rather than held in escrow.
pub fn bought(s: &BuyStart, meter: &[u8; 20], ev: &Purchased) -> Result<Bought, MeterError> {
    let same = ev.buyer == *meter && ev.listing_id == s.listing_id && ev.price == s.price;
    if !same || ev.escrowed {
        return Err(MeterError::Mismatch);
    }
    Ok(Bought { order_id: ev.order_id, listing_id: ev.listing_id, price: ev.price })
}
