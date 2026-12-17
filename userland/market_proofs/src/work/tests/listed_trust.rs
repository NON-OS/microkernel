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

//! The two catalogue gates of a release no operator signed, from the chain.

use super::listed::{listing, row, serve};
use super::words::{CHAIN, NOW};
use crate::chain_hosts::Host;
use crate::install_ready::arch::RUNNING_ARCH;
use crate::install_ready::ready;
use crate::install_ready::trust::{trust, Trust};
use crate::work::WorkCache;

fn trusted(signed: bool, row_words: Option<Vec<[u8; 32]>>, reproduced: bool) -> Trust {
    let (entry, rel) = listing();
    let mut c = WorkCache::default();
    trust(&Host, &mut c, signed, &entry, &rel, Some(CHAIN), NOW);
    if let Some(w) = row_words {
        serve(&mut c, &w, reproduced);
    }
    trust(&Host, &mut c, signed, &entry, &rel, Some(CHAIN), NOW)
}

#[test]
fn a_listed_and_reproduced_release_needs_no_operator() {
    let (_, rel) = listing();
    let yes = Trust { index: true, validated: true };
    assert_eq!(trusted(false, Some(row(&rel, 7, 0)), true), yes);
    let listed_only = Trust { index: true, validated: false };
    assert_eq!(trusted(false, Some(row(&rel, 7, 0)), false), listed_only);
    let no = Trust { index: false, validated: false };
    assert_eq!(trusted(false, Some(row(&rel, 7, 1)), true), no, "reproduced, withdrawn");
    assert_eq!(trusted(false, None, true), no, "nothing read");
}

#[test]
fn a_signed_index_keeps_the_operator_gates() {
    let (_, rel) = listing();
    assert_eq!(trusted(true, None, false), Trust::signed(true, &rel));
}

/// The flag the list shows beside a listing reads the chain the way the
/// install gate does, for a release only its publisher signed.
#[test]
fn the_list_flag_turns_ready_once_the_chain_lists_and_reproduced_it() {
    let (mut entry, mut rel) = listing();
    (entry.listing_id, entry.commerce) = ("community.notes".into(), None);
    rel.supported_arches = vec![RUNNING_ARCH.into()];
    (rel.kernel_abi_min, rel.zk_trailer_hash) = (1, [9; 32]);
    rel.validation.status = nonos_marketplace_abi::ValidationStatus::Pending;
    entry.releases = vec![rel.clone()];
    let mut c = WorkCache::default();
    let shown = |c: &mut WorkCache| {
        let t = trust(&Host, c, false, &entry, &rel, None, NOW);
        ready(t, &entry, &rel, true, false)
    };
    assert!(!shown(&mut c), "nothing read yet");
    serve(&mut c, &row(&rel, 7, 0), true);
    assert!(shown(&mut c));
    assert!(!ready(Trust::signed(false, &rel), &entry, &rel, true, false), "no chain asked");
}
