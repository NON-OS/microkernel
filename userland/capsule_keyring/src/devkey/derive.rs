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
//! The developer key of one app: Ed25519, its seed derived from the
//! keyring machine root and the app name under its own context, so two apps
//! of one machine have keys that no listing links, the same app has the
//! same key on every boot, and no other capsule or machine can derive any.
//! Nothing keeps it: it is derived for one op, and the seed and the private
//! half are wiped after.

use alloc::vec::Vec;

use nonos_ed25519::KeyPair;

use crate::wipe::wipe;

pub const CONTEXT: &str = "NONOS keyring developer key v2 per app";

/// What the seed of `app` is derived from: the root, then the name with its
/// length before it, so no two names share the bytes.
pub fn material(root: &[u8; 32], app: &[u8]) -> Vec<u8> {
    let mut m = Vec::with_capacity(36 + app.len());
    m.extend_from_slice(root);
    m.extend_from_slice(&(app.len() as u32).to_le_bytes());
    m.extend_from_slice(app);
    m
}

/// The key of `app`. No path returns before the seed and the material it
/// came from are wiped.
pub fn keypair(root: &[u8; 32], app: &[u8]) -> KeyPair {
    let mut material = material(root, app);
    let mut seed = blake3::derive_key(CONTEXT, &material);
    wipe(&mut material);
    let key = KeyPair::from_seed(seed);
    wipe(&mut seed);
    key
}

/// Whether the machine root failed for want of a TPM (the kernel answers
/// ENODEV): the Terminal then says why it cannot publish, not that the
/// image has no developer key.
pub fn no_tpm(e: i64) -> bool {
    e == -19
}

/// The id a person reads: BLAKE3-256 of the public key.
pub fn key_id(public: &[u8; 32]) -> [u8; 32] {
    *blake3::hash(public).as_bytes()
}
