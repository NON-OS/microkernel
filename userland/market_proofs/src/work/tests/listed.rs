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

//! A release no operator signed, trusted from its proven registry row.

use alloc::vec::Vec;

use nonos_marketplace_abi::MarketplaceEntry;
use nonos_marketplace_abi::{listing_id, release_hash, release_id, CapsuleRelease};

use super::rebuilt_fixture::{claim, A, DIGEST};
use super::words::{word, CHAIN, MS, NOW};
use crate::abi_v3::fixtures::sold;
use crate::bonds::Ask;
use crate::chain_hosts::Host;
use crate::work::{OnChain, WorkCache, LISTED_REFRESH_AFTER, VIEW_REBUILT, VIEW_RELEASE_OF};

pub(super) fn listing() -> (MarketplaceEntry, CapsuleRelease) {
    let entry = sold().entries[0].clone();
    let mut rel = entry.releases[0].clone();
    rel.package_hash = DIGEST;
    rel.ext.as_mut().unwrap().proof_anchors = Vec::from([A]);
    (entry, rel)
}

pub(super) fn row(rel: &CapsuleRelease, published: u128, withdrawn: u128) -> Vec<[u8; 32]> {
    let hash = release_hash(&Host, rel).unwrap();
    Vec::from([hash, [0xb0; 32], word(published), word(withdrawn)])
}

/// Answers every read: the registry row, then the reproduction asked.
pub(super) fn serve(c: &mut WorkCache, row: &[[u8; 32]], reproduced: bool) {
    let mut ask = c.next(MS);
    while let Some(a) = ask {
        let words = match a.view {
            VIEW_RELEASE_OF => row.to_vec(),
            VIEW_REBUILT => Vec::from([word(reproduced as u128)]),
            _ => claim([0; 32], 0),
        };
        ask = c.on_answer(Some(words), MS);
    }
}

fn on_chain(c: &mut WorkCache, e: &MarketplaceEntry, rel: &CapsuleRelease, now: u64) -> OnChain {
    c.on_chain(&Host, e, rel, CHAIN, now)
}

#[test]
fn the_row_is_asked_by_the_ids_the_registry_records() {
    let (entry, rel) = listing();
    let mut c = WorkCache::default();
    assert_eq!(c.on_chain(&Host, &entry, &rel, 0, NOW), OnChain::NoChain);
    assert_eq!(c.next(MS), None, "no chain, no read");
    assert_eq!(on_chain(&mut c, &entry, &rel, NOW), OnChain::Unread);
    let lid = listing_id(&Host, &entry.publisher_pubkey, &entry.listing_id);
    let args = Vec::from([lid, release_id(&Host, &lid, &rel.release_id)]);
    assert_eq!(c.next(MS), Some(Ask { chain: CHAIN, view: VIEW_RELEASE_OF, args }));
}

#[test]
fn a_live_row_with_the_release_hash_lists_the_release() {
    let (entry, rel) = listing();
    let mut c = WorkCache::default();
    on_chain(&mut c, &entry, &rel, NOW);
    serve(&mut c, &row(&rel, 7, 0), false);
    assert_eq!(on_chain(&mut c, &entry, &rel, NOW), OnChain::Listed);
    assert_eq!(c.next(MS), None, "fresh: not asked again");
    on_chain(&mut c, &entry, &rel, NOW + LISTED_REFRESH_AFTER);
    assert!(c.next(MS).is_some(), "due: asked again");
}

#[test]
fn a_withdrawn_unpublished_or_other_row_lists_nothing() {
    let (entry, rel) = listing();
    let mut other = rel.clone();
    other.package_hash = [0x77; 32];
    for words in [row(&rel, 7, 1), row(&rel, 0, 0), row(&other, 7, 0)] {
        let mut c = WorkCache::default();
        on_chain(&mut c, &entry, &rel, NOW);
        serve(&mut c, &words, false);
        assert_eq!(on_chain(&mut c, &entry, &rel, NOW), OnChain::NotListed);
    }
}

#[test]
fn an_answer_of_another_shape_keeps_the_row_unread() {
    let (entry, rel) = listing();
    let mut c = WorkCache::default();
    on_chain(&mut c, &entry, &rel, NOW);
    serve(&mut c, &row(&rel, 7, 0)[..3], false);
    assert_eq!(on_chain(&mut c, &entry, &rel, NOW), OnChain::Unread);
}
