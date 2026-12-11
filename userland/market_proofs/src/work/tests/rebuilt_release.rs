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
//! OP_GET_REBUILT for a release: its proof anchor words and its package
//! hash are read on the chain asked, and no chain asks nothing.

use alloc::vec::Vec;

use nonos_market_proto::Rebuilt;

use super::words::{CHAIN, MS, NOW};
use crate::abi_v3::fixtures::sold;
use crate::bonds::Ask;
use crate::work::{WorkCache, VIEW_REBUILT};

#[test]
fn a_release_is_read_by_its_anchors_and_package_on_the_chain_asked() {
    let mut c = WorkCache::default();
    let mut rel = sold().entries[0].releases[0].clone();
    assert_eq!(c.rebuilt_release(&rel, None, NOW), Rebuilt::NoAnchor, "no chain");
    assert_eq!(c.next(MS), None);
    assert_eq!(c.rebuilt_release(&rel, Some(CHAIN), NOW), Rebuilt::Unread);
    let first =
        Ask { chain: CHAIN, view: VIEW_REBUILT, args: Vec::from([[0xa1; 32], rel.package_hash]) };
    assert_eq!(c.next(MS), Some(first));
    rel.ext = None;
    assert_eq!(c.rebuilt_release(&rel, Some(CHAIN), NOW), Rebuilt::NoAnchor, "no anchors");
}
