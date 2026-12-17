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

//! The proof gate of a release published and trusted on this machine: its
//! proof anchor 1, the BLAKE3 of the start tag, proves it here and nowhere
//! else; a catalogue release, or a local one with no tag anchor, still fails.

use nonos_marketplace_abi::CapsuleRelease;

use crate::abi_v3::fixtures::plain_ext;
use crate::ingest::load_local;
use crate::install_ready::checks::evaluate;
use crate::install_ready::trust::Trust;
use crate::market_store::Store;

use super::signer::{local_blob, local_index, Signer, DEV};

const RECIPE: [u8; 32] = [0x0a; 32];
const TAG: [u8; 32] = [0x0b; 32];

fn release(anchors: Vec<[u8; 32]>) -> CapsuleRelease {
    let mut r = local_index("community.hello", DEV).entries[0].releases[0].clone();
    let mut ext = plain_ext();
    ext.proof_anchors = anchors;
    r.ext = Some(ext);
    r.zk_trailer_hash = [0; 32];
    r
}

fn proved(r: &CapsuleRelease, built_here: bool) -> bool {
    evaluate(Trust::signed(true, r), "community.hello", r, true, false, built_here)
        .attestation_present
}

#[test]
fn a_tag_anchor_proves_a_release_built_here() {
    assert!(proved(&release(vec![RECIPE, TAG]), true));
}

#[test]
fn the_tag_anchor_proves_nothing_for_a_release_not_built_here() {
    assert!(!proved(&release(vec![RECIPE, TAG]), false));
}

#[test]
fn a_release_built_here_without_a_tag_anchor_is_not_proved() {
    assert!(!proved(&release(vec![RECIPE]), true));
    assert!(!proved(&release(vec![RECIPE, [0; 32]]), true));
    assert!(!proved(&release(vec![]), true));
    let mut none = release(vec![RECIPE, TAG]);
    none.ext = None;
    assert!(!proved(&none, true));
}

#[test]
fn only_a_trusted_local_index_counts_as_built_here() {
    let mut store = Store::empty();
    let blob = local_blob(local_index("community.hello", DEV));
    let kept = load_local(&blob, &Signer).ok().expect("read");
    assert_eq!(store.keep_local(kept), Ok(()));
    assert!(!store.holding("community.hello").expect("held").built_here);
    assert_eq!(store.trust(DEV), Ok(()));
    assert!(store.holding("community.hello").expect("held").built_here);
}
