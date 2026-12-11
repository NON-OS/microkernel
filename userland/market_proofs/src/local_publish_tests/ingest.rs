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

//! A listing published on this machine (OP_PUBLISH_LOCAL): a one-entry index
//! its developer key signs, kept beside the operator catalogue and listed
//! with it, never as signed by the operator, and never claiming the
//! operator validated it.

use nonos_marketplace_abi::ValidationStatus;

use super::signer::{local_blob, local_index, Signer, DEV};
use crate::ingest::{load_local, IngestError};

fn refused(blob: &[u8]) -> Option<IngestError> {
    load_local(blob, &Signer).err()
}

#[test]
fn a_local_index_signed_by_its_key_is_read_but_not_as_the_operator() {
    let v =
        load_local(&local_blob(local_index("community.hello", DEV)), &Signer).ok().expect("read");
    assert!(!v.signature_verified, "a local index never passes the operator gate");
    let releases = v.index.entries[0].releases.len();
    assert_eq!(v.publisher_signature_verified, vec![true; releases]);
    assert_eq!(v.index.entries[0].listing_id, "community.hello");
}

#[test]
fn a_local_index_claiming_operator_validation_is_refused() {
    let mut index = local_index("community.hello", DEV);
    index.entries[0].releases[0].validation.status = ValidationStatus::Validated;
    assert!(refused(&local_blob(index)) == Some(IngestError::Malformed));
}

#[test]
fn two_entries_or_a_publisher_other_than_the_signer_is_refused() {
    let mut two = local_index("community.hello", DEV);
    let mut second = two.entries[0].clone();
    second.listing_id = String::from("community.other");
    two.entries.push(second);
    assert!(refused(&local_blob(two)) == Some(IngestError::Malformed));
    let mut other = local_index("community.hello", DEV);
    other.entries[0].publisher_pubkey = [9; 32];
    assert!(refused(&local_blob(other)) == Some(IngestError::Malformed));
}

#[test]
fn a_damaged_or_foreign_signature_is_refused() {
    let mut blob = local_blob(local_index("community.hello", DEV));
    let last = blob.len() - 1;
    blob[last] ^= 1;
    assert!(refused(&blob) == Some(IngestError::SignatureRefused));
    assert!(refused(b"not an index") == Some(IngestError::Malformed));
}

#[test]
fn a_local_listing_outside_the_community_namespace_is_refused() {
    for id in ["system.files", "linux.age", "communityx.app"] {
        assert!(refused(&local_blob(local_index(id, DEV))) == Some(IngestError::Malformed), "{id}");
    }
}
