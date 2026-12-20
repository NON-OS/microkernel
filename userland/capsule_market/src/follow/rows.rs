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
//! The local listings followed, the registry rows they wait on, and the
//! asks the plan makes of settle.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_marketplace_abi::{listing_id, release_id, Keccak, MarketplaceEntry};
use nonos_settle_proto::{Fetch, Listed};

use crate::work::ListedKey;

/// A local listing as the registry keys it, with the releases it holds.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Followed {
    pub id: String,
    pub chain: u64,
    pub listing: [u8; 32],
    pub held: Vec<[u8; 32]>,
}

impl Followed {
    /// None for a listing sold on no chain.
    pub fn of(k: &impl Keccak, e: &MarketplaceEntry) -> Option<Self> {
        let chain = e.token.chain_id;
        let listing = listing_id(k, &e.publisher_pubkey, &e.listing_id);
        let held = e.releases.iter().map(|r| release_id(k, &listing, &r.release_id)).collect();
        (chain != 0).then(|| Followed { id: e.listing_id.clone(), chain, listing, held })
    }
}

/// A registry row not yet held, waiting for its proof or its fetch.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Row {
    pub id: String,
    pub chain: u64,
    pub listed: Listed,
}

impl Row {
    pub(super) fn key(&self) -> ListedKey {
        ListedKey {
            chain: self.chain,
            listing: self.listed.listing_id,
            release: self.listed.release_id,
        }
    }
}

/// What the plan asks of settle.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Ask {
    Listing(Followed),
    Fetch(Fetch),
}
