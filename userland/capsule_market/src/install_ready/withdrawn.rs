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
//! The takedown gate: a release whose claim a jury refuted on
//! NoxReleaseRegistry is withdrawn, and INSTALL_READY, which the kernel asks
//! before every install, answers not ready for it. The registry is read on
//! the chain the request names, or else the chain the listing is sold on.
//! Until the market has read the claim the install is not held back by it.

use nonos_market_proto::Rebuilt;
use nonos_marketplace_abi::{CapsuleRelease, MarketplaceEntry};

use crate::work::WorkCache;

pub fn withdrawn(
    work: &mut WorkCache,
    entry: &MarketplaceEntry,
    release: &CapsuleRelease,
    chain: Option<u64>,
    now: u64,
) -> bool {
    let on = chain.unwrap_or(entry.token.chain_id);
    work.rebuilt_release(release, on, now) == Rebuilt::Withdrawn
}
