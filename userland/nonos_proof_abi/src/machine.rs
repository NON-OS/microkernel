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

//! The device proof of a machine, as a verifier asks for it: the scope and
//! the context are the nonce of the verifier alone, each in its own domain,
//! so the tag of a device links two proofs only when one nonce was used
//! twice. The registrar the device is enrolled under is bound by the public
//! device root of the statement, which the verifier holds to its pins.
//!
//! e   = words_of(BLAKE3("NONOS-MACHINE-SCOPE-v1" | nonce))[0..2]
//! ctx = words_of(BLAKE3("NONOS-MACHINE-CTX-v1" | nonce))

const SCOPE_DOMAIN: &[u8] = b"NONOS-MACHINE-SCOPE-v1";
const CTX_DOMAIN: &[u8] = b"NONOS-MACHINE-CTX-v1";

fn words(domain: &[u8], nonce: &[u8; 32]) -> [u64; 4] {
    let mut h = blake3::Hasher::new();
    h.update(domain);
    h.update(nonce);
    nox_verify::attest::digest_words(h.finalize().as_bytes())
}

/// The two scope words, each reduced below p as the gates read a digest.
pub fn machine_scope(nonce: &[u8; 32]) -> [u64; 2] {
    let w = words(SCOPE_DOMAIN, nonce);
    [w[0], w[1]]
}

/// The four context words.
pub fn machine_ctx(nonce: &[u8; 32]) -> [u64; 4] {
    words(CTX_DOMAIN, nonce)
}
