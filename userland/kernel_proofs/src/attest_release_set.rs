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

//! The release set (src/security/attest_registry/release_set.rs): what the
//! table runs, by measurement alone. Pids, caps, authority, the order
//! capsules started in and how many copies run never move it; any
//! measurement does; the firmware entry is not in it; and it is never a
//! value of the fold of the registry.

use crate::registry_support::{record, TABLE_IN_USE};
use crate::security::attest_registry::{
    forget_attested, record_firmware, registry_entries, registry_root, release_set_digest,
    ENTRY_LEN, FIRMWARE_PID, RELEASE_DOMAIN,
};
use crate::security::dev_roots::Authority;

/// The digest as the specification writes it, from the dumped entries.
fn by_the_spec(entries: &[u8]) -> [u8; 32] {
    let mut m: Vec<[u8; 32]> = entries
        .chunks_exact(ENTRY_LEN)
        .filter(|e| e[..4] != FIRMWARE_PID.to_be_bytes())
        .map(|e| e[4..36].try_into().unwrap())
        .collect();
    m.sort();
    m.dedup();
    let mut h = blake3::Hasher::new();
    h.update(RELEASE_DOMAIN);
    h.update(&(m.len() as u32).to_be_bytes());
    m.iter().for_each(|x| {
        h.update(x);
    });
    *h.finalize().as_bytes()
}

#[test]
fn the_digest_is_the_specification_s_over_the_table() {
    let _guard = TABLE_IN_USE.lock().unwrap();
    record(9301, 0x71, 1, Authority::Vendor);
    record(9302, 0x70, 2, Authority::Vendor);
    assert_eq!(release_set_digest(), by_the_spec(&registry_entries()));
    [9301, 9302].into_iter().for_each(forget_attested);
}

#[test]
fn pids_caps_authority_order_and_copies_do_not_move_it() {
    let _guard = TABLE_IN_USE.lock().unwrap();
    let before = release_set_digest();
    record(9311, 0x81, 1, Authority::Vendor);
    record(9312, 0x82, 2, Authority::Vendor);
    let first = (release_set_digest(), registry_root());
    [9311, 9312].into_iter().for_each(forget_attested);
    record(9322, 0x82, 64, Authority::Developer(1));
    record(9321, 0x81, 0, Authority::Vendor);
    record(9323, 0x81, 5, Authority::Vendor);
    assert_eq!(release_set_digest(), first.0);
    assert_ne!(registry_root(), first.1, "the root still names the pids and caps");
    [9321, 9322, 9323].into_iter().for_each(forget_attested);
    assert_eq!(release_set_digest(), before);
}

#[test]
fn any_measurement_moves_it() {
    let _guard = TABLE_IN_USE.lock().unwrap();
    record(9331, 0x91, 1, Authority::Vendor);
    let one = release_set_digest();
    forget_attested(9331);
    record(9331, 0x92, 1, Authority::Vendor);
    assert_ne!(release_set_digest(), one);
    record(9332, 0x93, 1, Authority::Vendor);
    let two = release_set_digest();
    assert_ne!(two, one);
    forget_attested(9332);
    assert_ne!(release_set_digest(), two, "a capsule leaving moves it");
    forget_attested(9331);
}

#[test]
fn the_firmware_entry_is_not_in_it() {
    let _guard = TABLE_IN_USE.lock().unwrap();
    record_firmware([0x11; 32]);
    let a = (release_set_digest(), registry_root());
    record_firmware([0x22; 32]);
    assert_eq!(release_set_digest(), a.0);
    assert_ne!(registry_root(), a.1);
    forget_attested(FIRMWARE_PID);
}

#[test]
fn it_is_domain_separated_from_the_fold_and_counts_distinct_images() {
    let _guard = TABLE_IN_USE.lock().unwrap();
    assert_ne!(RELEASE_DOMAIN, crate::security::attest_registry::DOMAIN);
    let mut h = blake3::Hasher::new();
    h.update(crate::security::attest_registry::DOMAIN);
    h.update(&0u32.to_be_bytes());
    let fold_of_nothing = *h.finalize().as_bytes();
    let mut h = blake3::Hasher::new();
    h.update(RELEASE_DOMAIN);
    h.update(&0u32.to_be_bytes());
    let set_of_nothing = *h.finalize().as_bytes();
    assert_ne!(fold_of_nothing, set_of_nothing);
    record(9341, 0xA1, 1, Authority::Vendor);
    record(9342, 0xA1, 1, Authority::Vendor);
    assert_eq!(release_set_digest(), by_the_spec(&registry_entries()));
    [9341, 9342].into_iter().for_each(forget_attested);
}
