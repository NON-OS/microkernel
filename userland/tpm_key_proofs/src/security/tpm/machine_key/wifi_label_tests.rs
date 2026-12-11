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

//! The saved Wi-Fi networks' key (ledger H-38). The record is sealed under
//! the unbound label `wifi/saved-networks`, shared by net.core, Settings and
//! the setup wizard, so the kernel derives it for those three alone.

use super::bound_label::{
    bound_label, KEYRING_NAMESPACE, NET_CORE_NAMESPACE, SETTINGS_NAMESPACE, SETUP_WIZARD_NAMESPACE,
};

const EPERM: i32 = 1;
const LABEL: &[u8] = b"wifi/saved-networks";

#[test]
fn the_three_that_share_the_record_get_its_key_unchanged() {
    for ns in [NET_CORE_NAMESPACE, SETTINGS_NAMESPACE, SETUP_WIZARD_NAMESPACE] {
        assert_eq!(bound_label(LABEL, Some(&ns)).unwrap(), LABEL, "the bytes the record was sealed under");
    }
}

#[test]
fn every_other_caller_is_refused() {
    for ns in [KEYRING_NAMESPACE, [0x41; 32], [0; 32]] {
        assert_eq!(bound_label(LABEL, Some(&ns)), Err(EPERM));
    }
    assert_eq!(bound_label(LABEL, None), Err(EPERM));
}

#[test]
fn the_label_is_the_one_the_wifi_client_seals_under() {
    let key = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../nonos_wifi_client/src/saved/key.rs"
    ))
    .unwrap();
    assert!(key.contains("const LABEL: &[u8] = b\"wifi/saved-networks\";"), "the client's label moved");
}

/// Each held namespace is BLAKE3 of the manifest namespace of its capsule, the
/// hash spawn records; a rename in a Capsule.mk must move it.
#[test]
fn the_held_namespaces_are_the_three_manifests() {
    for (mk, want) in [
        ("../capsule_net_core/Capsule.mk", NET_CORE_NAMESPACE),
        ("../capsule_settings/Capsule.mk", SETTINGS_NAMESPACE),
        ("../capsule_setup_wizard/Capsule.mk", SETUP_WIZARD_NAMESPACE),
    ] {
        // Named from this crate, so the flake carries each Capsule.mk with it.
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/").to_string() + mk;
        let text = std::fs::read_to_string(&path).unwrap();
        let ns = text
            .lines()
            .find_map(|l| l.strip_prefix("CAPSULE_NAMESPACE"))
            .and_then(|r| r.split(":=").nth(1))
            .map(str::trim)
            .unwrap_or_else(|| panic!("no CAPSULE_NAMESPACE in {mk}"));
        assert_eq!(*blake3::hash(ns.as_bytes()).as_bytes(), want, "{mk}: {ns}");
    }
}
