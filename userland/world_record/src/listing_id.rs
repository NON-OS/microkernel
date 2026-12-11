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

//! The id of a listing from its publisher ed25519 key and its app id, by
//! the rule of marketplace_abi: keccak256(LISTING_TAG, key, keccak256(app_id)),
//! each a whole 32-byte word (userland/marketplace_abi/src/ids/derive.rs).

use nonos_nox_config::LISTING_TAG;
use sha3::{Digest, Keccak256};

fn keccak(bytes: &[u8]) -> [u8; 32] {
    Keccak256::digest(bytes).into()
}

pub fn listing_id(publisher: &[u8; 32], app_id: &str) -> [u8; 32] {
    let mut pre = [0u8; 96];
    pre[..32].copy_from_slice(&LISTING_TAG);
    pre[32..64].copy_from_slice(publisher);
    pre[64..].copy_from_slice(&keccak(app_id.as_bytes()));
    keccak(&pre)
}

/// An app id a listing may carry: 1 to 64 bytes of lowercase letters,
/// digits, '.', '-' and '_'.
pub fn app_id_ok(id: &str) -> bool {
    (1..=crate::layout::APP_ID_MAX).contains(&id.len())
        && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b))
}
