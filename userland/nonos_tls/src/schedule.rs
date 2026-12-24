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

use super::digest::{Digest, Hash, MAX};
use super::traffic_keys::{wipe, Secrets, TrafficKeys};

/// The handshake traffic keys, given the hash of ClientHello..ServerHello.
/// Every secret is written where it will live; the early and derived
/// secrets on the way are wiped.
pub fn handshake_keys(shared: &[u8; 32], th: &[u8], suite: u16) -> Option<TrafficKeys> {
    let hash = Hash::of(suite);
    TrafficKeys::build(suite, |s| {
        let n = hash.out_len();
        let (zero, mut early, mut derived) = ([0u8; MAX], [0u8; MAX], [0u8; MAX]);
        let (base, _, _) = s.split_mut();
        let ok = super::hkdf::extract(hash, &zero[..n], &zero[..n], &mut early[..n])
            && secret(hash, &early[..n], b"derived", &hash.empty(), &mut derived[..n])
            && super::hkdf::extract(hash, &derived[..n], shared, base);
        wipe(&mut early);
        wipe(&mut derived);
        ok && stage(s, th, b"c hs traffic", b"s hs traffic", suite)
    })
}

/// A stage's two traffic secrets from its base, and the keys and IVs from
/// them, each written into `s` in place.
pub(super) fn stage(s: &mut Secrets, th: &[u8], c: &[u8], sv: &[u8], suite: u16) -> bool {
    let hash = Hash::of(suite);
    // The context is a transcript hash of the suite's own hash.
    if th.len() != hash.out_len() {
        return false;
    }
    let (base, client, server) = s.split_mut();
    if !(secret(hash, base, c, th, client) && secret(hash, base, sv, th, server)) {
        return false;
    }
    let k = s.keys_mut();
    key(hash, k.client_secret, suite, k.client_key)
        && iv(hash, k.client_secret, k.client_iv)
        && key(hash, k.server_secret, suite, k.server_key)
        && iv(hash, k.server_secret, k.server_iv)
}

pub(super) fn secret(
    hash: Hash,
    base: &[u8],
    label: &[u8],
    context: &[u8],
    out: &mut [u8],
) -> bool {
    super::expand_label::expand_label(hash, base, label, context, out)
}

/* Derive the record key. AES-128-GCM uses a 16-byte key, AES-256-GCM and
 * ChaCha20-Poly1305 a 32-byte key; the HKDF-Expand-Label length must match,
 * so the shorter key is derived into the low bytes and the record layer
 * reads only what its cipher needs. */
pub(super) fn key(hash: Hash, secret: &[u8], suite: u16, out: &mut [u8; 32]) -> bool {
    let len = if suite == super::constants::SUITE_AES128_GCM_SHA256 { 16 } else { 32 };
    super::expand_label::expand_label(hash, secret, b"key", &[], &mut out[..len])
}

pub(super) fn iv(hash: Hash, secret: &[u8], out: &mut [u8; 12]) -> bool {
    super::expand_label::expand_label(hash, secret, b"iv", &[], out)
}

/// The suite's hash of no bytes, which the "derived" steps take.
pub(super) fn empty(suite: u16) -> Digest {
    Hash::of(suite).empty()
}
