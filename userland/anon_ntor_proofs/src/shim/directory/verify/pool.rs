// NONOS Operating System (AGPL-3.0-or-later)
//! The crypto pool's RSA verify, answered on the host by the crypto capsule's
//! own scheme code.

#[path = "../../../../../capsule_crypto/src/server/handlers/rsa_scheme.rs"]
mod rsa_scheme;

const SCHEME_UNPREFIXED: u8 = 2;
pub const HASH_SHA256: u8 = 0;
pub const HASH_SHA1: u8 = 3;

/// Verify `signature` over `digest` under `spki`, as the pool does.
pub fn rsa_verify(hashid: u8, spki: &[u8], signature: &[u8], digest: &[u8]) -> bool {
    rsa_scheme::verify(SCHEME_UNPREFIXED, hashid, spki, signature, digest) == Some(true)
}
