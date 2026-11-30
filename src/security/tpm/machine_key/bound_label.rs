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

//! Machine keys bound to the capsule that asks.
//!
//! An unbound label names one key for every capsule holding Crypto. A label
//! that starts with BOUND_PREFIX names a key for its caller alone: the kernel
//! derives over the label followed by BLAKE3 of the caller's manifest
//! namespace, recorded at spawn. Two capsules naming the same bound label get
//! different keys, and none can name another's. The hash is a fixed length at
//! the end, so no two (label, namespace) pairs give the same bytes, and the
//! prefix keeps every bound label apart from the unbound and kernel ones.

extern crate alloc;

use alloc::vec::Vec;

/// The longest label the TPM is handed (consts.rs LABEL_MAX, which asserts
/// the two agree). Kept here so this file depends on nothing else, and
/// verification extracts it alone.
pub(crate) const LABEL_MAX: usize = 64;

/// The first byte of a bound label, beside the kernel's own prefix, 0.
pub const BOUND_PREFIX: u8 = 1;
/// The longest bound label a caller may name; the namespace hash follows it.
pub(crate) const BOUND_LABEL_MAX: usize = LABEL_MAX - 32;
const EPERM: i32 = 1;
const EINVAL: i32 = 22;

/// BLAKE3 of `systems.nonos.keyring`, the keyring's manifest namespace.
pub(crate) const KEYRING_NAMESPACE: [u8; 32] = [
    0xb4, 0x06, 0x62, 0xbe, 0xe3, 0xd4, 0x1b, 0x6a, 0xba, 0xa7, 0x1d, 0x85, 0x0d, 0x48, 0x59, 0x87,
    0x70, 0x63, 0xc8, 0x1e, 0xb8, 0x9b, 0x0e, 0x2e, 0x71, 0xa2, 0x79, 0xd7, 0x8e, 0x0a, 0xdd, 0xd9,
];
/// BLAKE3 of `systems.nonos.shield`, the shield's manifest namespace.
pub(crate) const SHIELD_NAMESPACE: [u8; 32] = [
    0x42, 0x44, 0xa5, 0x91, 0xe8, 0x1c, 0x74, 0xab, 0x62, 0xef, 0xa1, 0x29, 0xd4, 0xbf, 0x65, 0x5d,
    0xef, 0x7a, 0xd3, 0x39, 0xd4, 0x35, 0x3e, 0x32, 0xcf, 0x3e, 0xdb, 0xa1, 0x26, 0x9e, 0x2a, 0xaf,
];

/// BLAKE3 of `systems.nonos.net.core`, net.core's manifest namespace.
pub(crate) const NET_CORE_NAMESPACE: [u8; 32] = [
    0xc5, 0x28, 0x57, 0x46, 0xa7, 0xc7, 0x42, 0x57, 0x2f, 0x05, 0x23, 0x87, 0xa3, 0xe2, 0xe5, 0x31,
    0x30, 0x98, 0x1e, 0x66, 0x84, 0x11, 0x19, 0xea, 0xad, 0xca, 0x6e, 0x52, 0xed, 0x04, 0xb1, 0x9f,
];
/// BLAKE3 of `systems.nonos.app.settings`, Settings' manifest namespace.
pub(crate) const SETTINGS_NAMESPACE: [u8; 32] = [
    0xd9, 0xab, 0xce, 0xa0, 0x9c, 0x0b, 0xce, 0xc5, 0x98, 0xc6, 0xbc, 0xb9, 0x3d, 0x0a, 0xc1, 0xb4,
    0x39, 0x7e, 0xfe, 0x4a, 0x23, 0x19, 0x14, 0x63, 0x60, 0x3f, 0x51, 0x3e, 0xac, 0xd3, 0xb7, 0x0e,
];
/// BLAKE3 of `systems.nonos.app.setup_wizard`, the setup wizard's.
pub(crate) const SETUP_WIZARD_NAMESPACE: [u8; 32] = [
    0x6b, 0x66, 0xc8, 0xeb, 0x30, 0xe9, 0x81, 0x39, 0x93, 0x49, 0xe8, 0x84, 0xe2, 0xc4, 0x0f, 0x36,
    0x52, 0x3f, 0xa9, 0x62, 0xa3, 0x98, 0x20, 0xb6, 0x20, 0xbb, 0xff, 0xb6, 0x0b, 0x87, 0xec, 0x68,
];

/*
 * Unbound labels held to the namespaces beside them: derived for those
 * capsules, byte for byte as before, and refused to every other caller. `nonos.vault.root.v1` was the wallet vault's root
 * until it was bound (ledger H-21): records sealed under it still open, for
 * the keyring and the shield to seal them again under the bound root, but
 * any other Crypto holder that names it is refused, so the old root no
 * longer opens the wallet's words or account secret for a capsule that got
 * hold of a sealed blob. Nothing seals under it any more.
 *
 * `wifi/saved-networks` seals the saved networks and their passphrases,
 * one record the three capsules share: net.core joins with it, Settings and
 * the setup wizard save and forget networks. A bound label would give each
 * its own key, so it stays unbound and is held to the three (ledger H-38:
 * the record's tree is theirs alone too).
 */
/// Which held label `label` is: 0 none, 1 the vault's retired root, 2 the
/// saved networks. A number, not a slice, so verification extracts it.
fn held(label: &[u8]) -> u8 {
    if label == b"nonos.vault.root.v1" {
        1
    } else if label == b"wifi/saved-networks" {
        2
    } else {
        0
    }
}

/// Whether `namespace` is named for held label `which`; every entry is
/// here and nowhere else.
fn may_use(which: u8, namespace: &[u8; 32]) -> bool {
    match which {
        1 => *namespace == KEYRING_NAMESPACE || *namespace == SHIELD_NAMESPACE,
        2 => {
            *namespace == NET_CORE_NAMESPACE
                || *namespace == SETTINGS_NAMESPACE
                || *namespace == SETUP_WIZARD_NAMESPACE
        }
        _ => false,
    }
}

/// What the TPM derives for a caller's `label`. `namespace` is the caller's
/// namespace hash, which only a capsule the vendor root proved has. An
/// unbound label passes through unchanged, byte for byte, unless it is a
/// held one the caller is not named for (held, may_use).
pub fn bound_label(label: &[u8], namespace: Option<&[u8; 32]>) -> Result<Vec<u8>, i32> {
    let which = held(label);
    if which != 0 {
        let ok = match namespace {
            Some(n) => may_use(which, n),
            None => false,
        };
        return if ok { Ok(label.to_vec()) } else { Err(EPERM) };
    }
    if label.first() != Some(&BOUND_PREFIX) {
        return Ok(label.to_vec());
    }
    let namespace = match namespace {
        Some(n) => n,
        None => return Err(EPERM),
    };
    if label.len() > BOUND_LABEL_MAX {
        return Err(EINVAL);
    }
    let mut out = label.to_vec();
    out.extend_from_slice(namespace);
    Ok(out)
}
