//! Host stand-in for the two calls the handshake reaches for. Same signatures
//! and same return conventions, so the handshake code under test is
//! unmodified.
//!
//! These were syscalls. ed25519 left ring 0 for everything but boot-chain
//! verification, so the capsule now calls `nonos_ed25519` through its own
//! `crypto::ed25519` adapter, and this shim stands in for that instead. The
//! names are kept because the live-gateway harness links against them.
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};

/// Returns 64 on success, as the kernel wrapper does.
///
/// # Safety
/// `seed` points at 32 readable bytes, `message` at `message_len`, and `out`
/// at 64 writable bytes apart from both, as the caller passes of the handshake.
pub unsafe extern "C" fn crypto_ed25519_sign(
    seed: *const u8, message: *const u8, message_len: usize, out: *mut u8,
) -> i64 {
    // SAFETY: the contract of this fn gives every pointer and length used here.
    unsafe {
        let mut s = [0u8; 32];
        s.copy_from_slice(core::slice::from_raw_parts(seed, 32));
        let msg = core::slice::from_raw_parts(message, message_len);
        let sig = SigningKey::from_bytes(&s).sign(msg);
        core::ptr::copy_nonoverlapping(sig.to_bytes().as_ptr(), out, 64);
    }
    64
}

/// Returns 0 when the signature checks, as the kernel wrapper does.
///
/// # Safety
/// `pubkey` points at 32 readable bytes, `signature` at 64 and `message` at
/// `message_len`, as the caller passes of the handshake.
pub unsafe extern "C" fn crypto_ed25519_verify(
    pubkey: *const u8, signature: *const u8, message: *const u8, message_len: usize,
) -> i64 {
    // SAFETY: the contract of this fn gives every pointer and length used here.
    unsafe {
        let mut pk = [0u8; 32];
        pk.copy_from_slice(core::slice::from_raw_parts(pubkey, 32));
        let mut sg = [0u8; 64];
        sg.copy_from_slice(core::slice::from_raw_parts(signature, 64));
        let msg = core::slice::from_raw_parts(message, message_len);
        match VerifyingKey::from_bytes(&pk) {
            Ok(vk) => match vk.verify(msg, &Signature::from_bytes(&sg)) {
                Ok(()) => 0,
                Err(_) => -74,
            },
            Err(_) => -22,
        }
    }
}
