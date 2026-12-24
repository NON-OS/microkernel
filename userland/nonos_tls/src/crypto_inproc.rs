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
//! TLS's crypto in the caller, for a capsule that must not reach crypto_pool
//! (`inproc-crypto`). Same crates, same calls, same answers as the pool's
//! handlers (capsule_crypto `x25519_public.rs`, `x25519_shared.rs`,
//! `rsa_scheme.rs`, `p256_ecdsa_verify.rs`, `p384_ecdsa_verify.rs`,
//! `ed25519_verify.rs`); a key or
//! signature that will not decode is a failed check, as the pool's EINVAL is
//! to `crypto_status`.

#[path = "../../capsule_crypto/src/server/handlers/rsa_scheme.rs"]
mod rsa_scheme;

use p256::ecdsa::signature::hazmat::PrehashVerifier;

/// The pool's limits, kept here so a check refused there is refused here.
/// tls_proofs (`crypto_inproc_limits`) holds each to capsule_crypto's own
/// protocol constants, so a change on either side fails that test.
pub mod limits {
    /// An RSA key or signature: the pool's frame gives each length two bytes.
    pub const RSA_FIELD_MAX: usize = u16::MAX as usize;
    /// Scheme, hash id and the two lengths ahead of an RSA request's fields.
    pub const RSA_FIXED: usize = 6;
    /// The largest payload the pool decodes (`MAX_PAYLOAD_BYTES`).
    pub const PAYLOAD_MAX: usize = 1_048_896;
    /// Public key, signature and digest of one P-256 check (`P256_VERIFY_BYTES`).
    pub const P256_INPUT: usize = 65 + 64 + 32;
    /// The same for P-384 (`P384_VERIFY_BYTES`).
    pub const P384_INPUT: usize = 97 + 96 + 48;
    /// An X25519 key or point (`X25519_KEY_BYTES`).
    pub const X25519_KEY: usize = 32;
    /// The longest message one Ed25519 check takes (`MAX_VERIFY_MESSAGE_BYTES`).
    pub const ED25519_MESSAGE_MAX: usize = 1024 * 1024;
}

// The sizes the functions below take are these limits, checked when built.
const _: () = assert!(65 + 64 + 32 == limits::P256_INPUT);
const _: () = assert!(97 + 96 + 48 == limits::P384_INPUT);
const _: () = assert!(32 == limits::X25519_KEY);

/// RSA under `scheme`/`hashid`, as the pool's `OP_RSA_VERIFY`.
pub fn rsa(scheme: u8, hashid: u8, spki: &[u8], sig: &[u8], digest: &[u8]) -> bool {
    use limits::{PAYLOAD_MAX, RSA_FIELD_MAX, RSA_FIXED};
    // The pool's frame gives each length two bytes, and the pool decodes no
    // payload past its cap; keep both refusals.
    if spki.len() > RSA_FIELD_MAX || sig.len() > RSA_FIELD_MAX {
        return false;
    }
    let total = RSA_FIXED
        .checked_add(spki.len())
        .and_then(|n| n.checked_add(sig.len()))
        .and_then(|n| n.checked_add(digest.len()));
    if total.is_none_or(|n| n > PAYLOAD_MAX) {
        return false;
    }
    rsa_scheme::verify(scheme, hashid, spki, sig, digest) == Some(true)
}

/// ECDSA P-256 over a prehashed digest, as the pool's `OP_P256_ECDSA_VERIFY`.
pub fn p256(pk: &[u8; 65], sig: &[u8; 64], digest: &[u8; 32]) -> bool {
    let Ok(key) = p256::ecdsa::VerifyingKey::from_sec1_bytes(pk) else { return false };
    let Ok(sig) = p256::ecdsa::Signature::from_slice(sig) else { return false };
    key.verify_prehash(digest, &sig).is_ok()
}

/// ECDSA P-384 over a prehashed digest, as the pool's `OP_P384_ECDSA_VERIFY`.
pub fn p384(pk: &[u8; 97], sig: &[u8; 96], digest: &[u8; 48]) -> bool {
    let Ok(key) = p384::ecdsa::VerifyingKey::from_sec1_bytes(pk) else { return false };
    let Ok(sig) = p384::ecdsa::Signature::from_slice(sig) else { return false };
    key.verify_prehash(digest, &sig).is_ok()
}

/// Ed25519 over the whole of `msg`, as the pool's `OP_ED25519_VERIFY`:
/// strict, so a key or an R of small order fails, as does a message past
/// the pool's cap.
pub fn ed25519(pk: &[u8; 32], sig: &[u8; 64], msg: &[u8]) -> bool {
    if msg.len() > limits::ED25519_MESSAGE_MAX {
        return false;
    }
    let Ok(key) = ed25519_dalek::VerifyingKey::from_bytes(pk) else { return false };
    key.verify_strict(msg, &ed25519_dalek::Signature::from_bytes(sig)).is_ok()
}

/// The X25519 public key for `private`, as the pool's `OP_X25519_PUBLIC`.
pub fn x25519_public(private: &[u8; 32], public: &mut [u8; 32]) {
    let secret = scalar(private);
    public.copy_from_slice(x25519_dalek::PublicKey::from(&secret).as_bytes());
}

/// The X25519 agreement into `out`, as the pool's `OP_X25519_SHARED`: false,
/// with `out` untouched, when the peer's point forces an all-zero secret
/// (RFC 7748 section 6.1), which the pool also refuses.
pub fn x25519_shared(private: &[u8; 32], peer: &[u8; 32], out: &mut [u8; 32]) -> bool {
    let secret = scalar(private);
    let shared = secret.diffie_hellman(&x25519_dalek::PublicKey::from(*peer));
    if !shared.was_contributory() {
        return false;
    }
    out.copy_from_slice(shared.as_bytes());
    true
}

/// The private scalar as a StaticSecret, which wipes its own copy on drop
/// (`zeroize`). The copy taken here to hand it over is wiped as well, and the
/// caller wipes its own (flight.rs). One copy is out of reach: `[u8; 32]` is
/// `Copy` and x25519-dalek 2.0 builds a StaticSecret only from an array by
/// value, so the bytes pass through `from`'s own frame, which no safe code
/// can wipe. The pool's handlers have the same residual.
fn scalar(private: &[u8; 32]) -> x25519_dalek::StaticSecret {
    let mut copy = *private;
    let secret = x25519_dalek::StaticSecret::from(copy);
    wipe(&mut copy);
    secret
}

/// Zero `buf` with stores the compiler may not remove as dead.
fn wipe(buf: &mut [u8]) {
    for byte in buf.iter_mut() {
        // SAFETY: `byte` comes from iterating a live `&mut [u8]`, so it is
        // valid, aligned and exclusively ours for this one write.
        unsafe { core::ptr::write_volatile(byte, 0) };
    }
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
}
