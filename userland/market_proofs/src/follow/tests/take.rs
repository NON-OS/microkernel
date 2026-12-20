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
//! Fetched bytes are taken only as the release the proven row names.

use nonos_marketplace_abi::encode_release_document;

use super::fixture::{listed, listing};
use crate::chain_hosts::Host;
use crate::follow::{checked, Row};

fn row_for() -> (Row, nonos_marketplace_abi::CapsuleRelease) {
    let (entry, release) = listing();
    let listed = listed(&entry, &release);
    (Row { id: entry.listing_id.clone(), chain: 31_337, listed }, release)
}

#[test]
fn the_bytes_of_the_proven_release_are_taken() {
    let (row, release) = row_for();
    let bytes = encode_release_document(&release).expect("schema 3");
    assert_eq!(checked(&Host, &row, &bytes).map(|r| r.release_id), Some(release.release_id));
}

#[test]
fn bytes_of_another_release_are_refused() {
    let (row, mut release) = row_for();
    release.package_hash = [0x99; 32];
    let bytes = encode_release_document(&release).expect("schema 3");
    assert!(checked(&Host, &row, &bytes).is_none());
}

#[test]
fn a_release_under_another_id_is_refused() {
    let (mut row, release) = row_for();
    row.listed.release_id = [0x77; 32];
    let bytes = encode_release_document(&release).expect("schema 3");
    assert!(checked(&Host, &row, &bytes).is_none(), "the hash alone does not name the release");
}

#[test]
fn bytes_past_the_release_are_refused() {
    let (row, release) = row_for();
    let mut bytes = encode_release_document(&release).expect("schema 3");
    bytes.push(0);
    assert!(checked(&Host, &row, &bytes).is_none());
}
