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

//! The root of the vault under the binding rule of the kernel (ledger H-21). Every
//! record a capsule seals is keyed from the machine key under
//! nonos_vault::ROOT_LABEL, so that label must be bound: the kernel then
//! derives over it and the namespace of the caller, two capsules get different
//! roots, and a caller with no proven namespace gets none. The legacy label
//! is the unbound one records were sealed under before, which every Crypto
//! holder got: it may only open, never seal, and the kernel now derives it
//! only for the keyring and the shield, which carry records across.

use nonos_vault::{LEGACY_ROOT_LABEL, ROOT_LABEL};

use super::bound_label::{
    bound_label, BOUND_LABEL_MAX, BOUND_PREFIX, KEYRING_NAMESPACE, SHIELD_NAMESPACE,
};

const EPERM: i32 = 1;
/// Stand-ins for BLAKE3 of three namespaces, none of them the keyring or
//those of / the shield.
const KEYRING: [u8; 32] = [0x4b; 32];
const SHIELD: [u8; 32] = [0x53; 32];
const OTHER: [u8; 32] = [0x41; 32];

#[test]
fn the_vault_root_label_is_bound_and_within_the_kernels_limit() {
    assert_eq!(ROOT_LABEL.first(), Some(&BOUND_PREFIX));
    assert!(ROOT_LABEL.len() <= BOUND_LABEL_MAX);
    assert!(bound_label(ROOT_LABEL, Some(&KEYRING)).is_ok());
}

#[test]
fn each_capsule_gets_its_own_vault_root_and_no_other_capsule_can_name_it() {
    let keyring = bound_label(ROOT_LABEL, Some(&KEYRING)).unwrap();
    let shield = bound_label(ROOT_LABEL, Some(&SHIELD)).unwrap();
    let other = bound_label(ROOT_LABEL, Some(&OTHER)).unwrap();
    assert_ne!(keyring, shield);
    assert_ne!(keyring, other);
    assert_ne!(shield, other);
    // The label the TPM is given ends in the namespace of the caller, which the
    // kernel records at spawn: no caller can supply another.
    assert!(keyring.ends_with(&KEYRING));
}

#[test]
fn a_caller_with_no_proven_namespace_gets_no_vault_root() {
    assert_eq!(bound_label(ROOT_LABEL, None), Err(EPERM));
}

#[test]
fn the_legacy_root_is_derived_only_for_the_keyring_and_the_shield() {
    assert_ne!(LEGACY_ROOT_LABEL.first(), Some(&BOUND_PREFIX));
    assert_ne!(ROOT_LABEL, LEGACY_ROOT_LABEL);
    // The two that migrate records sealed under it get it, unchanged: the
    // records were sealed under exactly these bytes.
    for ns in [KEYRING_NAMESPACE, SHIELD_NAMESPACE] {
        assert_eq!(bound_label(LEGACY_ROOT_LABEL, Some(&ns)).unwrap(), LEGACY_ROOT_LABEL);
    }
    // Any other Crypto holder, proven or not, is refused.
    for ns in [KEYRING, SHIELD, OTHER] {
        assert_eq!(bound_label(LEGACY_ROOT_LABEL, Some(&ns)), Err(EPERM));
    }
    assert_eq!(bound_label(LEGACY_ROOT_LABEL, None), Err(EPERM));
}

#[test]
fn a_label_near_the_legacy_root_is_not_held() {
    for l in [&b"nonos.vault.root.v1\0"[..], b"nonos.vault.root.v", b"NONOS.VAULT.ROOT.V1"] {
        assert_eq!(bound_label(l, None).unwrap(), l);
    }
}

/// The held namespaces are BLAKE3 of the manifest namespaces the keyring and
/// the shield are built with; a rename in either Capsule.mk must move them.
#[test]
fn the_held_namespaces_are_the_keyring_and_shield_manifests() {
    for (mk, want) in [
        ("../capsule_keyring/Capsule.mk", KEYRING_NAMESPACE),
        ("../capsule_shield/Capsule.mk", SHIELD_NAMESPACE),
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
