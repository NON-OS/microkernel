// NONOS Operating System (AGPL-3.0-or-later)
//! Fixtures the kernel_check_tests parts share.

use super::*;

pub(super) const ROLLBACK: u32 = 7;

pub(super) struct Keys {
    pub(super) ed: SigningKey,
    pub(super) ed_pub: [u8; 32],
    pub(super) ed_id: [u8; 32],
    pub(super) pq_pub: [u8; nonos_mldsa65::PUBLIC_LEN],
    pub(super) pq: nonos_mldsa65::SecretKey,
}

/// Deterministic bytes, so a failure repeats.
pub(super) fn stream(seed: u64) -> impl FnMut(&mut [u8]) -> bool {
    let mut s = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    move |out: &mut [u8]| {
        for b in out {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            *b = s as u8;
        }
        true
    }
}

pub(super) fn keys(seed: u8) -> Keys {
    let ed = SigningKey::from_bytes(&[seed; 32]);
    let ed_pub = ed.verifying_key().to_bytes();
    let mut h = blake3::Hasher::new_derive_key("NONOS:KEYID:ED25519:v1");
    h.update(&ed_pub);
    let ed_id = *h.finalize().as_bytes();
    let (pq_pub, pq) = nonos_mldsa65::keypair(&mut stream(u64::from(seed))).unwrap();
    Keys { ed, ed_pub, ed_id, pq_pub, pq }
}

pub(super) fn anchors(k: &Keys) -> Anchors<'_> {
    Anchors { ed25519: &k.ed_pub, ed25519_id: &k.ed_id, mldsa65: &k.pq_pub }
}

pub(super) fn kernel() -> Vec<u8> {
    let mut k = vec![0u8; 4096];
    k[..4].copy_from_slice(b"\x7fELF");
    for (i, b) in k.iter_mut().enumerate().skip(4) {
        *b = (i * 31 + 7) as u8;
    }
    k
}

pub(super) struct Layout {
    pub(super) kernel: (usize, usize),
    pub(super) sig: (usize, usize),
    pub(super) proof: (usize, usize),
}
