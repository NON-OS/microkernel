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
//! Anchor 3 of a proposal (ADR 0003): BLAKE3 of the receipt of the build,
//! or the hash the keyring answered for the receipt quoted at publish; the
//! keyring reads it back to bind the quote to the ask on the strip.

#[path = "support/app.rs"]
mod common;

use common::built;
use nonos_dev_listing::{proposal, proposal_quoted, receipt_anchor};

const KEY: [u8; 32] = [9; 32];

#[test]
fn anchor_3_is_the_receipt_or_the_kept_hash_and_nothing_else_changes() {
    let m = nonos_dev::parse(common::MANIFEST).unwrap();
    let b = built(&m);
    let plain = proposal(&b, KEY);
    assert_eq!(receipt_anchor(&plain, KEY), Ok(*blake3::hash(b.receipt).as_bytes()));
    let kept = [0x5a; 32];
    let quoted = proposal_quoted(&b, KEY, kept);
    assert_eq!(receipt_anchor(&quoted, KEY), Ok(kept));
    assert_eq!(plain.len(), quoted.len());
    let differ: Vec<usize> = (0..plain.len()).filter(|&i| plain[i] != quoted[i]).collect();
    assert!(differ.len() <= 32 && !differ.is_empty(), "only the anchor bytes: {differ:?}");
    assert_eq!(proposal_quoted(&b, KEY, *blake3::hash(b.receipt).as_bytes()), plain);
}

#[test]
fn a_proposal_for_another_key_or_cut_short_has_no_anchor() {
    let m = nonos_dev::parse(common::MANIFEST).unwrap();
    let plain = proposal(&built(&m), KEY);
    assert!(receipt_anchor(&plain, [8; 32]).is_err());
    assert!(receipt_anchor(&plain[..plain.len() - 1], KEY).is_err());
    assert!(receipt_anchor(&[], KEY).is_err());
}
