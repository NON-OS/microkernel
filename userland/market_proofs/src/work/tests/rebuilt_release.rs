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
//! OP_GET_REBUILT and the takedown gate for a release: its proof anchor
//! words and package hash are read on the chain asked, or else the chain
//! the listing is sold on; a withdrawn release is not ready to install.

use alloc::vec::Vec;

use nonos_market_proto::Rebuilt;

use super::rebuilt_fixture::{claim, serve, A, DIGEST};
use super::words::{CHAIN, MS, NOW};
use crate::abi_v3::fixtures::sold;
use crate::bonds::Ask;
use crate::install_ready::withdrawn::withdrawn;
use crate::work::{WorkCache, REFUTED, VIEW_REBUILT};

#[test]
fn a_release_is_read_by_its_anchors_and_package() {
    let mut c = WorkCache::default();
    let mut rel = sold().entries[0].releases[0].clone();
    assert_eq!(c.rebuilt_release(&rel, 0, NOW), Rebuilt::NoAnchor, "no chain");
    assert_eq!(c.next(MS), None);
    assert_eq!(c.rebuilt_release(&rel, CHAIN, NOW), Rebuilt::Unread);
    let first =
        Ask { chain: CHAIN, view: VIEW_REBUILT, args: Vec::from([[0xa1; 32], rel.package_hash]) };
    assert_eq!(c.next(MS), Some(first));
    rel.ext = None;
    assert_eq!(c.rebuilt_release(&rel, CHAIN, NOW), Rebuilt::NoAnchor, "no anchors");
}

#[test]
fn a_withdrawn_release_is_held_back_on_the_chain_asked_or_sold_on() {
    let entry = sold().entries[0].clone();
    let mut rel = entry.releases[0].clone();
    rel.package_hash = DIGEST;
    rel.ext.as_mut().unwrap().proof_anchors = Vec::from([A]);
    let mut c = WorkCache::default();
    assert!(!withdrawn(&mut c, &entry, &rel, None, NOW), "nothing read: not held back");
    let asked = c.next(MS).map(|a| a.chain);
    assert_eq!(asked, Some(entry.token.chain_id), "no chain named: the chain it is sold on");
    assert!(c.on_answer(Some(Vec::from([[0; 32]])), MS).is_some(), "then its claim");
    c.on_answer(Some(claim(A, REFUTED)), MS);
    assert!(withdrawn(&mut c, &entry, &rel, None, NOW));
    assert!(!withdrawn(&mut c, &entry, &rel, Some(CHAIN), NOW), "another chain, not read yet");
    serve(&mut c, &[], &[(A, REFUTED)], MS);
    assert!(withdrawn(&mut c, &entry, &rel, Some(CHAIN), NOW));
}
