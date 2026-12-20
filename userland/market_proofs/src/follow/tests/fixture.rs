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
//! A local listing on the test chain, a release it does not hold yet, the
//! registry row naming that release, and a settle that answers view 40.

use alloc::vec::Vec;

use nonos_marketplace_abi::{listing_id, release_hash, release_id};
use nonos_marketplace_abi::{CapsuleRelease, MarketplaceEntry};
use nonos_settle_proto::Listed;

use crate::abi_v3::fixtures::sold;
use crate::chain_hosts::Host;
use crate::follow::Followed;
use crate::work::{WorkCache, VIEW_RELEASE_OF};

pub const URI: &[u8] = b"https://releases.example/hello/2";
pub const CHAIN: u64 = 31_337;
pub const NOW: u64 = 1_800_000_000;
pub const MS: u64 = NOW * 1000;

fn word(v: u128) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[16..].copy_from_slice(&v.to_be_bytes());
    w
}

/// The listing, holding none of its releases yet, and its newest release.
pub fn listing() -> (MarketplaceEntry, CapsuleRelease) {
    let mut entry = sold().entries[0].clone();
    entry.token.chain_id = CHAIN;
    let release = entry.releases[0].clone();
    entry.releases.clear();
    (entry, release)
}

pub fn followed(entry: &MarketplaceEntry) -> Followed {
    Followed::of(&Host, entry).expect("sold on a chain")
}

/// The Published row the logs give for `release`.
pub fn listed(entry: &MarketplaceEntry, release: &CapsuleRelease) -> Listed {
    let listing = listing_id(&Host, &entry.publisher_pubkey, &entry.listing_id);
    Listed {
        listing_id: listing,
        release_id: release_id(&Host, &listing, &release.release_id),
        release_hash: release_hash(&Host, release).expect("schema 3"),
        bond_id: [0xb0; 32],
        block: 7,
        uri: URI.to_vec(),
    }
}

/// The view 40 words: releaseHash, bondId, publishedAt, withdrawn.
pub fn row(hash: [u8; 32], withdrawn: bool) -> Vec<[u8; 32]> {
    Vec::from([hash, [0xb0; 32], word(1), word(u128::from(withdrawn))])
}

/// Answers each read the cache queued with `words`.
pub fn prove(work: &mut WorkCache, words: &[[u8; 32]]) {
    let mut ask = work.next(MS);
    while let Some(a) = ask {
        assert_eq!(a.view, VIEW_RELEASE_OF);
        ask = work.on_answer(Some(words.to_vec()), MS);
    }
}
