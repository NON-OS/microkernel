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

//! Reading back what was kept on disk gives the store publishing it gave:
//! the same listings, serials, trust and gates; a file named for another
//! listing, or one a publish would refuse, is not kept.

use crate::ingest::{load_local, IngestError};
use crate::local_keep::{decode_keys, encode_keys, listing_path};
use crate::market_store::{NotKept, NotRestored, Store};

use super::signer::{local_blob, local_index, Signer, DEV};

const OTHER: [u8; 32] = [0x55; 32];

fn blobs() -> Vec<(&'static str, Vec<u8>)> {
    let mut newer = local_index("community.hello", DEV);
    newer.serial += 1;
    vec![
        ("community.hello", local_blob(local_index("community.hello", DEV))),
        ("community.hello", local_blob(newer)),
        ("community.theirs", local_blob(local_index("community.theirs", OTHER))),
    ]
}

type Seen = (String, u64, bool, Vec<bool>, Vec<String>);

/// What a store holds, as far as a client or the readiness gate can tell.
fn seen(store: &Store) -> Vec<Seen> {
    let row = |a: &crate::market_store::Accepted| {
        let entry = &a.index.entries[0];
        let checks = entry.releases.iter().map(|r| r.validation.validator_id.clone()).collect();
        let pubsig = a.publisher_signature_verified.clone();
        (entry.listing_id.clone(), a.index.serial, a.signature_verified, pubsig, checks)
    };
    store.sources().map(row).collect()
}

#[test]
fn reading_back_kept_files_gives_the_store_publishing_gave() {
    let mut published = Store::empty();
    // What the tree holds after: the last blob kept for each listing id.
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for (id, blob) in blobs() {
        let v = load_local(&blob, &Signer).ok().expect("a local index");
        assert_eq!(published.keep_local(v), Ok(()));
        let path = listing_path(id).expect("a safe id");
        files.retain(|(p, _)| *p != path);
        files.push((path, blob));
    }
    assert_eq!(published.trust(DEV), Ok(()));
    let keys_file = encode_keys(published.trusted_keys());

    let mut restored = Store::empty();
    let keys = decode_keys(&keys_file).expect("read back");
    files.sort();
    for (path, blob) in &files {
        let id = path.trim_start_matches(crate::local_keep::PREFIX).trim_end_matches(".bin");
        assert!(restored.restore_local(&Signer, id, blob).is_ok());
    }
    keys.into_iter().for_each(|k| assert_eq!(restored.trust(k), Ok(())));
    assert_eq!(seen(&restored), seen(&published));
    assert_eq!(restored.trusted_keys(), published.trusted_keys());
}

#[test]
fn a_file_named_for_another_listing_is_not_kept() {
    let mut store = Store::empty();
    let blob = local_blob(local_index("community.hello", DEV));
    let r = store.restore_local(&Signer, "community.other", &blob);
    assert!(r == Err(NotRestored::Misnamed));
    assert!(store.holding("community.hello").is_none());
}

#[test]
fn a_file_a_publish_would_refuse_is_not_kept() {
    let mut store = Store::empty();
    let mut blob = local_blob(local_index("community.hello", DEV));
    let last = blob.len() - 1;
    blob[last] ^= 1;
    let r = store.restore_local(&Signer, "community.hello", &blob);
    assert!(r == Err(NotRestored::Refused(IngestError::SignatureRefused)));
    let fresh = local_blob(local_index("community.hello", DEV));
    assert!(store.restore_local(&Signer, "community.hello", &fresh).is_ok());
    let again = store.restore_local(&Signer, "community.hello", &fresh);
    assert!(again == Err(NotRestored::NotKept(NotKept::Stale)));
}
