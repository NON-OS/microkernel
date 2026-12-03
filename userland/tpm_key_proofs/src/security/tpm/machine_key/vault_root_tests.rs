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

//! The vault's root under the kernel's binding rule (ledger H-21). Every
//! record a capsule seals is keyed from the machine key under
//! nonos_vault::ROOT_LABEL, so that label must be bound: the kernel then
//! derives over it and the caller's namespace, two capsules get different
//! roots, and a caller with no proven namespace gets none. The legacy label
//! is the unbound one records were sealed under before, which every Crypto
//! holder got: it may only open, never seal.

use nonos_vault::ROOT_LABEL;

use super::bound_label::{bound_label, BOUND_LABEL_MAX, BOUND_PREFIX};

const EPERM: i32 = 1;
/// Stand-ins for BLAKE3 of the keyring's and the shield's namespaces, and of
/// a third capsule's (the audio player, say).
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
    // The label the TPM is given ends in the caller's namespace, which the
    // kernel records at spawn: no caller can supply another's.
    assert!(keyring.ends_with(&KEYRING));
}

#[test]
fn a_caller_with_no_proven_namespace_gets_no_vault_root() {
    assert_eq!(bound_label(ROOT_LABEL, None), Err(EPERM));
}
