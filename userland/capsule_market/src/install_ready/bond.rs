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

//! The bond gate: the bond of a sold listing is active, at
//! least MIN_BOND and, in escrow, at least the price, on the chain the
//! request names, as the cache of the market read it under an hour ago. No
//! chain, or no reading, is Unread, and that never passes. The code is
//! The last byte of INSTALL_READY (v1.4.35). The byte of a Work sale is the work
//! gate instead: its listing and the order of this machine (crate::work).

use nonos_market_proto::BondCode;
use nonos_marketplace_abi::{bond_verdict, BondVerdict, MarketplaceEntry, SettleMode};

use crate::bonds::BondCache;
use crate::work::{work_gate, WorkCache};

pub fn bond_gate(
    cache: &mut BondCache,
    work: &mut WorkCache,
    entry: &MarketplaceEntry,
    chain: Option<u64>,
    now: u64,
) -> BondCode {
    if let Some(code) = work_gate(work, entry, chain, now) {
        return code;
    }
    let Some(c) = entry.commerce.as_ref().filter(|c| c.settle_mode != SettleMode::Free) else {
        return BondCode::NotNeeded;
    };
    let Some(chain) = chain else { return BondCode::Unread };
    let got = cache.reading((chain, c.bond_id), now);
    let min = got.map_or(0, |g| g.1);
    code(bond_verdict(entry, got.map(|g| g.0).as_ref(), min, now))
}

fn code(v: BondVerdict) -> BondCode {
    match v {
        BondVerdict::NotNeeded => BondCode::NotNeeded,
        BondVerdict::Active => BondCode::Active,
        BondVerdict::Unread => BondCode::Unread,
        BondVerdict::NotThisListing => BondCode::NotThisListing,
        BondVerdict::Inactive => BondCode::Inactive,
        BondVerdict::BelowMinimum => BondCode::BelowMinimum,
        BondVerdict::PriceAboveBond => BondCode::PriceAboveBond,
    }
}
