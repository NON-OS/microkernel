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
//! The bond byte of INSTALL_READY for a Work sale: the listing and this
//! the order of the machine for it, from the work cache (work_verdict). Pure.

use nonos_market_proto::BondCode;
use nonos_marketplace_abi::{work_verdict, MarketplaceEntry, SettleMode, WorkVerdict};

use super::cache::WorkCache;

/// None for an entry not sold under Work, whose bond gate is that of the bond.
pub fn work_gate(
    cache: &mut WorkCache,
    entry: &MarketplaceEntry,
    chain: Option<u64>,
    now: u64,
) -> Option<BondCode> {
    let c = entry.commerce.as_ref().filter(|c| c.settle_mode == SettleMode::Work)?;
    let Some(chain) = chain else { return Some(BondCode::Unread) };
    let key = (chain, c.bond_id);
    let listing = cache.listing(key, now);
    let owned = cache.ownership(key, now);
    Some(match work_verdict(entry, listing.as_ref(), owned, now) {
        WorkVerdict::NotWork => BondCode::NotNeeded,
        WorkVerdict::Unread => BondCode::Unread,
        WorkVerdict::Differs => BondCode::WorkDiffers,
        WorkVerdict::NotBought => BondCode::NotBought,
        WorkVerdict::Bought => BondCode::Active,
    })
}
