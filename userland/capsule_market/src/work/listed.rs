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

//! The row NoxListingRegistry keeps for a release, read through settle
//! view 40, which settle answers from a storage proof against a verified
//! head and never on the word of one host. A release no operator signed is
//! listed when that row holds its release hash, was published and is not
//! withdrawn: only a bonded machine can write the row, and the publisher
//! key is part of the listing id, so the row needs no catalogue key.

use alloc::vec::Vec;

use nonos_marketplace_abi::{listing_id, release_hash, release_id, Keccak};
use nonos_marketplace_abi::{CapsuleRelease, MarketplaceEntry};

use super::cache::{Read, WorkCache};
use super::refresh::put;

pub const VIEW_RELEASE_OF: u16 = 40;
pub const LISTED_REFRESH_AFTER: u64 = 1_800;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ListedKey {
    pub chain: u64,
    pub listing: [u8; 32],
    pub release: [u8; 32],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ListedRow {
    pub release_hash: [u8; 32],
    /// Published and not withdrawn.
    pub live: bool,
    pub read_at: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OnChain {
    /// Chain 0, or a schema 2 release, which has no release hash.
    NoChain,
    Unread,
    Listed,
    /// No row, another release hash, or withdrawn.
    NotListed,
}

impl ListedKey {
    pub fn ask(&self) -> (u16, Vec<[u8; 32]>) {
        (VIEW_RELEASE_OF, Vec::from([self.listing, self.release]))
    }
}

impl WorkCache {
    /// What the registry row of `release` says, queuing a read when missing
    /// or due.
    pub fn on_chain(
        &mut self,
        k: &impl Keccak,
        entry: &MarketplaceEntry,
        release: &CapsuleRelease,
        chain: u64,
        now: u64,
    ) -> OnChain {
        let Some(hash) = release_hash(k, release).filter(|_| chain != 0) else {
            return OnChain::NoChain;
        };
        let listing = listing_id(k, &entry.publisher_pubkey, &entry.listing_id);
        let key =
            ListedKey { chain, listing, release: release_id(k, &listing, &release.release_id) };
        self.proven(key, &hash, now)
    }

    /// What the row of `key` says of a release hashing to `hash`, queuing a
    /// read when missing or due.
    pub fn proven(&mut self, key: ListedKey, hash: &[u8; 32], now: u64) -> OnChain {
        let row = self.listed.iter().find(|r| r.0 == key).map(|r| r.1);
        if row.is_none_or(|r| now.saturating_sub(r.read_at) >= LISTED_REFRESH_AFTER) {
            self.want(Read::Listed(key));
        }
        match row {
            None => OnChain::Unread,
            Some(r) if r.live && r.release_hash == *hash => OnChain::Listed,
            Some(_) => OnChain::NotListed,
        }
    }

    /// Keeps the answer to view 40: releaseHash, bondId, publishedAt and
    /// withdrawn. Any other shape keeps nothing, so the row stays unread.
    pub(super) fn put_listed(&mut self, key: ListedKey, words: &[[u8; 32]], now: u64) {
        let [release_hash, _, published_at, withdrawn] = words else { return };
        let live = *published_at != [0; 32] && *withdrawn == [0; 32];
        let row = ListedRow { release_hash: *release_hash, live, read_at: now };
        put(&mut self.listed, key, row, |r| r.read_at);
    }
}
