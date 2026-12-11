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
//! The install gate of a listing sold under SettleMode::Work
//! (nox/package/contracts/spec/INSTALL-GATE.md): the work listing the commerce
//! block names sells once, outright, at the block price, unit and payee;
//! and the meter of this machine holds a paid order for it. Both readings come
//! from the chain through settle, under BOND_MAX_AGE old.

use super::bond::BOND_MAX_AGE;
use super::work_reading::{WorkListing, WorkOrder, ORDER_PAID, WORK_PAID};
use crate::types::{MarketplaceEntry, SettleMode};

/// What the meter said of this listing, and the chain of its order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ownership {
    /// No answer from the meter, or no reading of the order yet.
    Unknown,
    /// The meter holds no order for it.
    NotOwned,
    /// The order of the meter, as the chain read it, bought by `buyer`.
    Owned { order: WorkOrder, buyer: [u8; 20] },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WorkVerdict {
    /// Not sold under Work: this gate does not apply.
    NotWork,
    /// The listing or the order was not read under BOND_MAX_AGE ago.
    Unread,
    /// The listing on chain is not the one the commerce block describes.
    Differs,
    /// No paid order of this machine for the listing.
    NotBought,
    Bought,
}

fn fresh(read_at: u64, now: u64) -> bool {
    read_at <= now && now - read_at <= BOND_MAX_AGE
}

pub fn work_verdict(
    entry: &MarketplaceEntry,
    listing: Option<&WorkListing>,
    owned: Ownership,
    now: u64,
) -> WorkVerdict {
    let Some(c) = entry.commerce.as_ref().filter(|c| c.settle_mode == SettleMode::Work) else {
        return WorkVerdict::NotWork;
    };
    let Some(l) = listing.filter(|l| fresh(l.read_at, now)) else {
        return WorkVerdict::Unread;
    };
    let same = l.price_model == WORK_PAID
        && l.price == c.unit_price
        && l.unit == c.unit
        && l.payout == c.payee;
    if !same {
        return WorkVerdict::Differs;
    }
    match owned {
        Ownership::Unknown => WorkVerdict::Unread,
        Ownership::NotOwned => WorkVerdict::NotBought,
        Ownership::Owned { order, .. } if !fresh(order.read_at, now) => WorkVerdict::Unread,
        Ownership::Owned { order, buyer } => {
            let paid = order.state == ORDER_PAID
                && order.listing_id == c.bond_id
                && order.buyer == buyer
                && order.price == c.unit_price;
            match paid {
                true => WorkVerdict::Bought,
                false => WorkVerdict::NotBought,
            }
        }
    }
}
