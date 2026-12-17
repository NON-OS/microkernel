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
