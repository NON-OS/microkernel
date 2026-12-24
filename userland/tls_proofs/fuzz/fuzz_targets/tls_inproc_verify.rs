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

//! The in-process crypto backend (`nonos_tls` `inproc-crypto`) over any key,
//! signature, digest, message and peer point: never a panic, an agreement
//! both sides reach alike, `out` left alone on a refused point, and a
//! signature made from the input accepted while the same signature with one
//! bit flipped, or over another digest or message, is not.

#![no_main]

#[path = "../../../nonos_tls/src/crypto_inproc.rs"]
mod crypto_inproc;

use libfuzzer_sys::fuzz_target;
use p256::ecdsa::signature::hazmat::PrehashSigner;

fn take<const N: usize>(data: &mut &[u8]) -> Option<[u8; N]> {
    let (head, rest) = data.split_first_chunk::<N>()?;
    *data = rest;
    Some(*head)
}

fn x25519(mut data: &[u8]) {
    let (Some(a), Some(b), Some(peer)) =
        (take::<32>(&mut data), take::<32>(&mut data), take::<32>(&mut data))
    else {
        return;
    };
    let mut out = [0x5a; 32];
    if !crypto_inproc::x25519_shared(&a, &peer, &mut out) {
        assert_eq!(out, [0x5a; 32], "out written on a refused point");
    }
    let (mut pa, mut pb) = ([0u8; 32], [0u8; 32]);
    crypto_inproc::x25519_public(&a, &mut pa);
    crypto_inproc::x25519_public(&b, &mut pb);
    let (mut ab, mut ba) = ([0u8; 32], [0u8; 32]);
    let one = crypto_inproc::x25519_shared(&a, &pb, &mut ab);
    let two = crypto_inproc::x25519_shared(&b, &pa, &mut ba);
    // Both public keys are on the prime-order subgroup: never refused.
    assert!(one && two, "a real public key refused");
    assert_eq!(ab, ba, "the two sides disagree");
}

fn p256(mut data: &[u8]) {
    let (Some(scalar), Some(digest), Some(bit)) =
        (take::<32>(&mut data), take::<32>(&mut data), take::<2>(&mut data))
    else {
        return;
    };
    // Raw input as key and signature: any answer, no panic.
    if let (Some(pk), Some(sig)) = (take::<65>(&mut data), take::<64>(&mut data)) {
        let _ = crypto_inproc::p256(&pk, &sig, &digest);
    }
    let Ok(key) = p256::ecdsa::SigningKey::from_bytes(&scalar.into()) else { return };
    let pk: [u8; 65] = key.verifying_key().to_sec1_point(false).as_bytes().try_into().unwrap();
    let sig: p256::ecdsa::Signature = key.sign_prehash(&digest).unwrap();
    let sig: [u8; 64] = sig.to_bytes().into();
    assert!(crypto_inproc::p256(&pk, &sig, &digest), "a good signature refused");
    let at = u16::from_le_bytes(bit) as usize % 512;
    let mut bad = sig;
    bad[at / 8] ^= 1 << (at % 8);
    assert!(!crypto_inproc::p256(&pk, &bad, &digest), "signature bit {at} flipped, accepted");
    let mut other = digest;
    other[at % 32] ^= 1 << (at % 8);
    assert!(!crypto_inproc::p256(&pk, &sig, &other), "another digest accepted");
}

fn p384(mut data: &[u8]) {
    use p384::ecdsa::signature::hazmat::PrehashSigner as _;
    let (Some(scalar), Some(digest), Some(bit)) =
        (take::<48>(&mut data), take::<48>(&mut data), take::<2>(&mut data))
    else {
        return;
    };
    if let (Some(pk), Some(sig)) = (take::<97>(&mut data), take::<96>(&mut data)) {
        let _ = crypto_inproc::p384(&pk, &sig, &digest);
    }
    let Ok(key) = p384::ecdsa::SigningKey::from_bytes(&scalar.into()) else { return };
    let pk: [u8; 97] = key.verifying_key().to_sec1_point(false).as_bytes().try_into().unwrap();
    let sig: p384::ecdsa::Signature = key.sign_prehash(&digest).unwrap();
    let sig: [u8; 96] = sig.to_bytes().as_slice().try_into().unwrap();
    assert!(crypto_inproc::p384(&pk, &sig, &digest), "a good signature refused");
    let at = u16::from_le_bytes(bit) as usize % 768;
    let mut bad = sig;
    bad[at / 8] ^= 1 << (at % 8);
    assert!(!crypto_inproc::p384(&pk, &bad, &digest), "signature bit {at} flipped, accepted");
}

fn rsa(mut data: &[u8]) {
    // Scheme, hash, key length; the rest split between key, signature and digest.
    let Some([scheme, hash, split, dsplit]) = take::<4>(&mut data) else { return };
    let key_len = (split as usize * data.len()) / 255;
    let (spki, rest) = data.split_at(key_len);
    let dig_len = (dsplit as usize % 65).min(rest.len());
    let (digest, sig) = rest.split_at(dig_len);
    let _ = crypto_inproc::rsa(scheme, hash, spki, sig, digest);
}

fn ed25519(mut data: &[u8]) {
    use ed25519_dalek::Signer;
    let (Some(seed), Some(bit)) = (take::<32>(&mut data), take::<2>(&mut data)) else {
        return;
    };
    // Raw input as key and signature: any answer, no panic.
    if let (Some(pk), Some(sig)) = (take::<32>(&mut data), take::<64>(&mut data)) {
        let _ = crypto_inproc::ed25519(&pk, &sig, data);
    }
    let key = ed25519_dalek::SigningKey::from_bytes(&seed);
    let pk = key.verifying_key().to_bytes();
    let sig = key.sign(data).to_bytes();
    assert!(crypto_inproc::ed25519(&pk, &sig, data), "a good signature refused");
    let at = u16::from_le_bytes(bit) as usize % 512;
    let mut bad = sig;
    bad[at / 8] ^= 1 << (at % 8);
    assert!(!crypto_inproc::ed25519(&pk, &bad, data), "signature bit {at} flipped, accepted");
    let mut other = data.to_vec();
    other.push(bit[0]);
    assert!(!crypto_inproc::ed25519(&pk, &sig, &other), "another message accepted");
}

fuzz_target!(|data: &[u8]| {
    let Some((&op, rest)) = data.split_first() else { return };
    match op % 5 {
        0 => x25519(rest),
        1 => p256(rest),
        2 => p384(rest),
        3 => rsa(rest),
        _ => ed25519(rest),
    }
});
