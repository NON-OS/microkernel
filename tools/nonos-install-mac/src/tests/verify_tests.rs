// NONOS Operating System (AGPL-3.0-or-later)
//! boot.bin admitted only with its published SHA-256 and both release
//! signatures over the domain-separated message, by the named signers.

use crate::boot_object::DOMAIN;
use crate::verify::{check, message, mldsa65_id, sha256_hex, Keys, Refused, BUNDLE_MAGIC};
use ed25519_dalek::{Signer, SigningKey};

pub struct TestKeys {
    ed: SigningKey,
    pub ed_pub: [u8; 32],
    pub ed_id: [u8; 32],
    pub pq_pub: [u8; nonos_mldsa65::PUBLIC_LEN],
    pq: nonos_mldsa65::SecretKey,
}

fn stream(seed: u64) -> impl FnMut(&mut [u8]) -> bool {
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

pub fn test_keys(seed: u8) -> TestKeys {
    let ed = SigningKey::from_bytes(&[seed; 32]);
    let ed_pub = ed.verifying_key().to_bytes();
    let mut h = blake3::Hasher::new_derive_key("NONOS:KEYID:ED25519:v1");
    h.update(&ed_pub);
    let ed_id = *h.finalize().as_bytes();
    let (pq_pub, pq) = nonos_mldsa65::keypair(&mut stream(u64::from(seed))).unwrap();
    TestKeys { ed, ed_pub, ed_id, pq_pub, pq }
}

impl TestKeys {
    pub fn keys(&self) -> Keys<'_> {
        Keys { ed25519: &self.ed_pub, ed25519_id: &self.ed_id, mldsa65: &self.pq_pub }
    }

    pub fn sign(&self, object: &[u8]) -> Vec<u8> {
        let m = message(object);
        let mut b = BUNDLE_MAGIC.to_vec();
        b.extend_from_slice(&self.ed_id);
        b.extend_from_slice(&self.ed.sign(&m).to_bytes());
        b.extend_from_slice(&mldsa65_id(&self.pq_pub));
        b.extend_from_slice(&nonos_mldsa65::sign(&self.pq, &m, &mut stream(9)).unwrap());
        b
    }
}

pub fn object() -> Vec<u8> {
    (0..150_000u32).map(|i| (i * 31 + 7) as u8).collect()
}

#[test]
fn a_signed_object_with_its_digest_is_admitted() {
    let k = test_keys(1);
    let o = object();
    assert_eq!(check(&o, &sha256_hex(&o).to_uppercase(), &k.sign(&o), &k.keys()), Ok(()));
}

#[test]
fn another_digest_is_refused_before_any_signature() {
    let k = test_keys(2);
    let o = object();
    let mut other = sha256_hex(&o).into_bytes();
    other[0] = if other[0] == b'0' { b'1' } else { b'0' };
    assert_eq!(
        check(&o, std::str::from_utf8(&other).unwrap(), &k.sign(&o), &k.keys()),
        Err(Refused::Digest)
    );
}

#[test]
fn every_part_of_the_object_and_both_signatures_count() {
    let k = test_keys(3);
    let o = object();
    let sig = k.sign(&o);
    let mut changed = o.clone();
    changed[0x800] ^= 1;
    let r = check(&changed, &sha256_hex(&changed), &sig, &k.keys());
    assert_eq!(
        r,
        Err(Refused::Signature { ed25519: false, mldsa65: false }),
        "the stage itself is covered"
    );
    for (at, want) in [(41, (false, true)), (200, (true, false))] {
        let mut s = sig.clone();
        s[at] ^= 1;
        let r = check(&o, &sha256_hex(&o), &s, &k.keys());
        assert_eq!(r, Err(Refused::Signature { ed25519: want.0, mldsa65: want.1 }), "byte {at}");
    }
}

#[test]
fn other_signers_or_another_layout_are_refused() {
    let (k, other) = (test_keys(4), test_keys(5));
    let o = object();
    let sha = sha256_hex(&o);
    assert_eq!(check(&o, &sha, &other.sign(&o), &k.keys()), Err(Refused::Bundle));
    let sig = k.sign(&o);
    assert_eq!(check(&o, &sha, &sig[..sig.len() - 1], &k.keys()), Err(Refused::Bundle));
    let mut magic = sig.clone();
    magic[0] ^= 1;
    assert_eq!(check(&o, &sha, &magic, &k.keys()), Err(Refused::Bundle));
}

#[test]
fn a_kernel_signature_message_is_not_a_boot_object_message() {
    assert!(message(&object()).starts_with(DOMAIN));
    assert_eq!(DOMAIN, b"NONOS:APPLE:BOOT-OBJECT:v1\0");
}
