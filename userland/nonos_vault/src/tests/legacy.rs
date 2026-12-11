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

//! Records sealed before the root became bound (ledger H-21).
//!
//! Every record on a machine today was sealed under the unbound root, with
//! the old label bytes as the salt of HKDF. The keyring and the shield open one
//! with the legacy root and seal it again under the bound one, which works
//! only while the derivation is the one that sealed it: the salt must stay
//! those bytes, whatever the label of the root becomes.

use crate::subkey::SALT;
use crate::{open, LEGACY_ROOT_LABEL, ROOT_LABEL};

use super::*;

/// "the seed phrase" sealed for `wallet.account` under ROOT with NONCE by
/// the vault as it was before ROOT_LABEL changed (a later change^), byte for byte.
const OLD_BLOB: [u8; 55] = [
    0x4e, 0x4f, 0x4e, 0x4f, 0x53, 0x56, 0x4c, 0x54, 0x02, 0x00, 0x0e, 0x00, 0x11, 0x11, 0x11,
    0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1e, 0x22, 0xc8, 0xab, 0xcb, 0x47,
    0x8f, 0x3e, 0xe3, 0xfb, 0xa5, 0x00, 0x95, 0xb9, 0xd1, 0x4f, 0x6e, 0xe9, 0x2b, 0x0e, 0xf5,
    0x36, 0x97, 0x4a, 0x03, 0x60, 0x31, 0x96, 0x8b, 0x26, 0x76,
];

#[test]
fn a_record_the_old_code_sealed_still_opens() {
    let mut out = alloc::vec![0u8; OLD_BLOB.len() - crate::OVERHEAD];
    let n = open(&ROOT, b"wallet.account", &OLD_BLOB, &mut out).expect("an old record opens");
    assert_eq!(&out[..n], b"the seed phrase");
}

#[test]
fn the_same_root_still_seals_the_same_bytes() {
    // The derivation did not move: only the root tells old from new.
    assert_eq!(sealed(b"wallet.account", b"the seed phrase"), OLD_BLOB);
}

#[test]
fn the_salt_is_the_old_labels_bytes_not_the_new_ones() {
    assert_eq!(SALT, LEGACY_ROOT_LABEL);
    assert_ne!(SALT, ROOT_LABEL);
}
