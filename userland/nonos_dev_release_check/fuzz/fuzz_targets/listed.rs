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
//! What another machine checks of a release of an app built with
//! The sealed index of a listing published on another machine: any bytes
//! are read whole or refused, and a listing that reads names as its
//! publisher the operator key of the index, under which the index and its
//! one release both verify. Nothing passes that the key did not sign.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_dev_release_check::listed;
use nonos_ed25519::{verify, Signature};
use nonos_marketplace_abi::{decode_index, release_signing_bytes};

fn signed(key: &[u8; 32], bytes: &[u8], sig: &[u8]) -> bool {
    <[u8; 64]>::try_from(sig).is_ok_and(|s| verify(key, bytes, &Signature::from_bytes(&s)))
}

fuzz_target!(|data: &[u8]| {
    let Some(l) = listed(data, "app-name") else { return };
    let Ok(d) = decode_index(data) else { panic!("a listing that does not decode") };
    let (index, r) = (&d.index, &d.index.entries[0].releases[0]);
    assert_eq!(l.publisher, index.operator_pubkey);
    assert!(signed(&l.publisher, d.signed_bytes, &index.index_signature));
    assert!(signed(&l.publisher, &release_signing_bytes(r), &r.publisher_signature));
    assert_eq!(l.package_hash, r.package_hash);
});
