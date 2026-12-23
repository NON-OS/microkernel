// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! A loader names its kernel keys release keys only when both are the ones the
//! repository publishes, by the rule the build script includes.

include!("../../build_trust/key_class.rs");

const ED: &[u8; 32] = include_bytes!("../../../nonos-data/trust/keys/kernel_signing_ed25519.pub");
const PQ: &[u8; 1963] = include_bytes!("../../../nonos-data/trust/keys/kernel_mldsa65.pub");

fn published() -> Option<(Vec<u8>, Vec<u8>)> {
    Some((ED.to_vec(), PQ.to_vec()))
}

fn mldsa65() -> [u8; 1952] {
    PQ[11..].try_into().unwrap()
}

#[test]
fn both_published_keys_make_a_release_loader() {
    assert_eq!(is_release_key(ED, &mldsa65(), published()), Some(true));
    let enveloped = [&b"NONOSPK1"[..], ED].concat();
    assert_eq!(is_release_key(ED, &mldsa65(), Some((enveloped, PQ.to_vec()))), Some(true));
}

#[test]
fn one_other_key_is_enough_for_development() {
    let (mut ed, mut pq) = (*ED, mldsa65());
    ed[0] ^= 1;
    pq[1951] ^= 1;
    assert_eq!(is_release_key(&ed, &mldsa65(), published()), Some(false));
    assert_eq!(is_release_key(ED, &pq, published()), Some(false));
    assert_eq!(is_release_key(&ed, &pq, published()), Some(false));
}

#[test]
fn without_published_keys_nothing_is_said() {
    assert_eq!(is_release_key(ED, &mldsa65(), None), None);
    assert_eq!(is_release_key(ED, &mldsa65(), Some((Vec::new(), PQ.to_vec()))), None);
    assert_eq!(is_release_key(ED, &mldsa65(), Some((ED.to_vec(), Vec::new()))), None);
}

#[test]
fn the_build_compares_the_files_this_test_reads() {
    for (path, end) in [
        (PUBLISHED_ED25519, "keys/kernel_signing_ed25519.pub"),
        (PUBLISHED_MLDSA65, "keys/kernel_mldsa65.pub"),
    ] {
        assert!(path.starts_with("../nonos-data/trust/") && path.ends_with(end), "{path}");
    }
}
