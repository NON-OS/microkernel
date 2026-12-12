// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! keccak-256 and X25519 on the host, as the crate tests bring them.

use nonos_marketplace_abi::Keccak;
use nonos_nox_chunks::X25519;
use sha3::{Digest, Keccak256};
use x25519_dalek::{PublicKey, StaticSecret};

pub struct K;
impl Keccak for K {
    fn keccak256(&self, d: &[u8]) -> [u8; 32] {
        Keccak256::digest(d).into()
    }
}

pub struct D;
impl X25519 for D {
    fn dh(&self, sk: &[u8; 32], pk: &[u8; 32]) -> [u8; 32] {
        StaticSecret::from(*sk).diffie_hellman(&PublicKey::from(*pk)).to_bytes()
    }
    fn public(&self, sk: &[u8; 32]) -> [u8; 32] {
        PublicKey::from(&StaticSecret::from(*sk)).to_bytes()
    }
}

/// 32 bytes from `b` at `at`, zero past its end.
pub fn word(b: &[u8], at: usize) -> [u8; 32] {
    let mut w = [0u8; 32];
    b.iter().skip(at).zip(w.iter_mut()).for_each(|(s, d)| *d = *s);
    w
}
